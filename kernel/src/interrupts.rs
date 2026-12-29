use crate::arch::{inb, outb};
use crate::{gdt, serial_println};
use core::sync::atomic::{AtomicU64, Ordering};
use lazy_static::lazy_static;
use pc_keyboard::{layouts, HandleControl, Keyboard, ScancodeSet1};
use pic8259::ChainedPics;
use spin::Mutex;
use x86_64::structures::idt::{
    InterruptDescriptorTable, InterruptStackFrame, PageFaultErrorCode,
};
use x86_64::VirtAddr;

pub const PIC_1_OFFSET: u8 = 32;
pub const PIC_2_OFFSET: u8 = PIC_1_OFFSET + 8;

pub static PICS: Mutex<ChainedPics> =
    Mutex::new(unsafe { ChainedPics::new(PIC_1_OFFSET, PIC_2_OFFSET) });

#[derive(Clone, Copy)]
#[repr(u8)]
pub enum Irq {
    Timer = PIC_1_OFFSET,
    Keyboard = PIC_1_OFFSET + 1,
    Mouse = PIC_2_OFFSET + 4,
}

impl Irq {
    pub fn as_usize(self) -> usize { self as u8 as usize }
}

lazy_static! {
    static ref IDT: InterruptDescriptorTable = {
        let mut idt = InterruptDescriptorTable::new();
        idt.breakpoint.set_handler_fn(breakpoint_handler);
        idt.page_fault.set_handler_fn(page_fault_handler);
        unsafe {
            idt.double_fault
                .set_handler_fn(double_fault_handler)
                .set_stack_index(gdt::DOUBLE_FAULT_IST_INDEX);
        }
        unsafe {
            idt[Irq::Timer as u8].set_handler_addr(VirtAddr::new(timer_stub as usize as u64));
        }
        idt[Irq::Keyboard as u8].set_handler_fn(keyboard_handler);
        idt[Irq::Mouse as u8].set_handler_fn(crate::input::mouse_handler);
        idt
    };
}

pub fn init_idt() {
    IDT.load();
}

extern "x86-interrupt" fn breakpoint_handler(frame: InterruptStackFrame) {
    serial_println!("EXCEPTION: breakpoint {:#?}", frame);
}

extern "x86-interrupt" fn page_fault_handler(
    frame: InterruptStackFrame,
    code: PageFaultErrorCode,
) {
    use x86_64::registers::control::Cr2;
    serial_println!("PAGE FAULT at {:?}", Cr2::read());
    serial_println!("error: {:?}\n{:#?}", code, frame);
    loop { x86_64::instructions::hlt(); }
}

extern "x86-interrupt" fn double_fault_handler(
    frame: InterruptStackFrame,
    _code: u64,
) -> ! {
    panic!("DOUBLE FAULT\n{:#?}", frame);
}

pub fn init_pit(hz: u32) {
    let divisor = (1_193_182 / hz) as u16;
    unsafe {
        outb(0x43, 0x36);
        outb(0x40, (divisor & 0xFF) as u8);
        outb(0x40, (divisor >> 8) as u8);
    }
}

pub static TICKS: AtomicU64 = AtomicU64::new(0);

core::arch::global_asm!(r#"
.global timer_stub
timer_stub:
    push rax
    push rcx
    push rdx
    push rsi
    push rdi
    push r8
    push r9
    push r10
    push r11
    cld
    call timer_tick
    pop r11
    pop r10
    pop r9
    pop r8
    pop rdi
    pop rsi
    pop rdx
    pop rcx
    pop rax
    iretq
"#);

extern "C" { pub fn timer_stub(); }

#[no_mangle]
extern "C" fn timer_tick() {
    TICKS.fetch_add(1, Ordering::Relaxed);
    unsafe { PICS.lock().notify_end_of_interrupt(Irq::Timer as u8); }
}

lazy_static! {
    static ref KEYBOARD: Mutex<Keyboard<layouts::Us104Key, ScancodeSet1>> =
        Mutex::new(Keyboard::new(
            ScancodeSet1::new(),
            layouts::Us104Key,
            HandleControl::Ignore,
        ));
}

extern "x86-interrupt" fn keyboard_handler(_f: InterruptStackFrame) {
    let sc = unsafe { inb(0x60) };
    let mut kb = KEYBOARD.lock();
    if let Ok(Some(ev)) = kb.add_byte(sc) {
        if let Some(key) = kb.process_keyevent(ev) {
            crate::input::push(crate::input::Event::Key(key));
        }
    }
    unsafe { PICS.lock().notify_end_of_interrupt(Irq::Keyboard as u8); }
}

#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

extern crate alloc;

mod arch;
mod serial;
mod gfx;
mod canvas;
mod gdt;
mod interrupts;
mod input;
mod memory;
mod heap;
mod task;
mod wm;
mod ata;
mod fs;
mod notes;

use bootloader_api::{config::Mapping, entry_point, info::MemoryRegions, BootInfo, BootloaderConfig};
use core::panic::PanicInfo;
use x86_64::VirtAddr;

pub static BOOTLOADER_CONFIG: BootloaderConfig = {
    let mut config = BootloaderConfig::new_default();
    config.mappings.physical_memory = Some(Mapping::Dynamic);
    config.kernel_stack_size = 128 * 1024;
    config
};

entry_point!(kernel_main, config = &BOOTLOADER_CONFIG);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    serial::init();
    serial_println!("booting");

    let phys_off = VirtAddr::new(boot_info.physical_memory_offset.into_option().unwrap());
    let regions: &'static MemoryRegions = &boot_info.memory_regions;
    let fb = boot_info.framebuffer.as_mut().unwrap();
    let info = fb.info();
    let mut screen = gfx::Screen { buf: fb.buffer_mut(), info };

    gdt::init();
    interrupts::init_idt();

    let mut mapper = unsafe { memory::init(phys_off) };
    let mut frames = unsafe { memory::BootFrameAllocator::new(regions) };
    heap::init(&mut mapper, &mut frames).expect("heap");

    unsafe { interrupts::PICS.lock().initialize(); }
    unsafe { interrupts::PICS.lock().write_masks(0xF8, 0xEF); }
    interrupts::init_pit(100);
    input::init_mouse();
    x86_64::instructions::interrupts::enable();

    task::init();
    let disk = match fs::init() {
        Ok(_) => true,
        Err(_) => { serial_println!("no disk"); false }
    };

    let (w, h) = (screen.width(), screen.height());
    let mut wm = wm::Wm::new(w, h);
    wm.open(80, 60, 520, 340, "Notes", alloc::boxed::Box::new(notes::Notes::new(disk)));
    let mut back = canvas::Canvas::new(w, h);

    loop {
        while let Some(ev) = input::pop() { wm.handle(ev); }
        wm.tick();
        wm.draw(&mut back);
        screen.flip(&back);
        task::yield_now();
        x86_64::instructions::hlt();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    serial_println!("PANIC: {}", info);
    loop {
        unsafe { core::arch::asm!("hlt") }
    }
}

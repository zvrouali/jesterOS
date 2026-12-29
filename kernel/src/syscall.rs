use x86_64::registers::model_specific::{Efer, EferFlags, LStar, SFMask, Star};
use x86_64::registers::rflags::RFlags;
use x86_64::VirtAddr;

core::arch::global_asm!(r#"
.global syscall_entry
syscall_entry:
    mov [rip + USER_RSP], rsp
    mov rsp, [rip + KERNEL_RSP]
    push rcx
    push r11
    mov rcx, rdx
    mov rdx, rsi
    mov rsi, rdi
    mov rdi, rax
    call syscall_dispatch
    pop r11
    pop rcx
    mov rsp, [rip + USER_RSP]
    sysretq

.global enter_user
enter_user:
    push 0x1b
    push rsi
    push 0x202
    push 0x23
    push rdi
    iretq
"#);

#[no_mangle] static mut USER_RSP: u64 = 0;
#[no_mangle] static mut KERNEL_RSP: u64 = 0;

extern "C" {
    fn syscall_entry();
    fn enter_user(entry: u64, user_stack_top: u64) -> !;
}

pub fn init_syscall(kernel_stack_top: u64, sels: &Selectors) {
    unsafe {
        KERNEL_RSP = kernel_stack_top;
        Efer::update(|f| *f |= EferFlags::SYSTEM_CALL_EXTENSIONS);
        LStar::write(VirtAddr::new(syscall_entry as usize as u64));
        SFMask::write(RFlags::INTERRUPT_FLAG);
        Star::write(sels.user_code, sels.user_data, sels.kernel_code, sels.kernel_data)
            .unwrap();
    }
}

const USER_LIMIT: u64 = 0x0000_7fff_ffff_0000;

#[no_mangle]
extern "C" fn syscall_dispatch(num: u64, a1: u64, a2: u64, _a3: u64) -> u64 {
    match num {
        0 => { crate::serial_println!("user exited"); loop { x86_64::instructions::hlt(); } }
        1 => {
            if a2 > 4096 || a1 >= USER_LIMIT || a1 + a2 >= USER_LIMIT { return u64::MAX; }
            let bytes = unsafe { core::slice::from_raw_parts(a1 as *const u8, a2 as usize) };
            if let Ok(s) = core::str::from_utf8(bytes) {
                crate::serial_println!("{}", s);
            }
            0
        }
        _ => u64::MAX,
    }
}

core::arch::global_asm!(r#"
.global user_prog_start
.global user_prog_end
user_prog_start:
    mov rax, 1
    lea rdi, [rip + 2f]
    mov rsi, 14
    syscall
    mov rax, 0
    syscall
2:  .ascii "hello userland"
user_prog_end:
"#);

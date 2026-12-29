use alloc::{boxed::Box, vec::Vec};
use spin::Mutex;
use x86_64::instructions::interrupts;

core::arch::global_asm!(r#"
.global switch_context
switch_context:
    push rbp
    push rbx
    push r12
    push r13
    push r14
    push r15
    mov [rdi], rsp
    mov rsp, rsi
    pop r15
    pop r14
    pop r13
    pop r12
    pop rbx
    pop rbp
    ret

.global task_start
task_start:
    sti
    call r12
    call task_exit
"#);

extern "C" {
    fn switch_context(old_sp: *mut u64, new_sp: u64);
    fn task_start();
}

struct Task {
    sp: u64,
    dead: bool,
    _stack: Option<Box<[u64]>>,
}

struct Sched {
    tasks: Vec<Task>,
    current: usize,
}

static SCHED: Mutex<Sched> = Mutex::new(Sched { tasks: Vec::new(), current: 0 });

pub fn init() {
    SCHED.lock().tasks.push(Task { sp: 0, dead: false, _stack: None });
}

pub fn spawn(f: fn()) {
    let stack = alloc::vec![0u64; 8192].into_boxed_slice();
    let base = stack.as_ptr() as u64;
    let top = (base + 8192 * 8) & !0xF;
    let sp = top - 56;
    unsafe {
        let p = sp as *mut u64;
        *p.add(0) = 0;
        *p.add(1) = 0;
        *p.add(2) = 0;
        *p.add(3) = f as usize as u64;
        *p.add(4) = 0;
        *p.add(5) = 0;
        *p.add(6) = task_start as usize as u64;
    }
    interrupts::without_interrupts(|| {
        SCHED.lock().tasks.push(Task { sp, dead: false, _stack: Some(stack) });
    });
}

pub fn yield_now() {
    let was_on = interrupts::are_enabled();
    interrupts::disable();
    let pending = {
        let mut s = SCHED.lock();
        let n = s.tasks.len();
        let cur = s.current;
        let mut next = (cur + 1) % n;
        while s.tasks[next].dead && next != cur {
            next = (next + 1) % n;
        }
        if next == cur {
            None
        } else {
            s.current = next;
            let old = &mut s.tasks[cur].sp as *mut u64;
            let new = s.tasks[next].sp;
            Some((old, new))
        }
    };
    if let Some((old, new)) = pending {
        unsafe { switch_context(old, new) };
    }
    if was_on {
        interrupts::enable();
    }
}

#[no_mangle]
extern "C" fn task_exit() -> ! {
    interrupts::without_interrupts(|| {
        let mut s = SCHED.lock();
        let c = s.current;
        s.tasks[c].dead = true;
    });
    loop { yield_now(); }
}

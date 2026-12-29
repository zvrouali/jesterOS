use crate::arch::{inb, outb};
use crate::interrupts::{Irq, PICS};
use pc_keyboard::DecodedKey;
use spin::Mutex;
use x86_64::structures::idt::InterruptStackFrame;

#[derive(Clone, Copy)]
pub enum Event {
    Key(DecodedKey),
    Mouse { dx: i16, dy: i16, buttons: u8 },
}

const N: usize = 256;

struct Queue { buf: [Option<Event>; N], head: usize, tail: usize }

static Q: Mutex<Queue> = Mutex::new(Queue { buf: [None; N], head: 0, tail: 0 });

pub fn push(e: Event) {
    let mut q = Q.lock();
    let next = (q.head + 1) % N;
    if next != q.tail {
        let h = q.head;
        q.buf[h] = Some(e);
        q.head = next;
    }
}

pub fn pop() -> Option<Event> {
    x86_64::instructions::interrupts::without_interrupts(|| {
        let mut q = Q.lock();
        if q.head == q.tail { return None; }
        let t = q.tail;
        let e = q.buf[t].take();
        q.tail = (t + 1) % N;
        e
    })
}

fn wait_write() { unsafe { while inb(0x64) & 2 != 0 {} } }
fn wait_read() { unsafe { while inb(0x64) & 1 == 0 {} } }

fn mouse_cmd(b: u8) -> u8 {
    unsafe {
        wait_write(); outb(0x64, 0xD4);
        wait_write(); outb(0x60, b);
        wait_read(); inb(0x60)
    }
}

pub fn init_mouse() {
    unsafe {
        wait_write(); outb(0x64, 0xA8);
        wait_write(); outb(0x64, 0x20);
        wait_read();
        let cfg = inb(0x60) | 0b10;
        wait_write(); outb(0x64, 0x60);
        wait_write(); outb(0x60, cfg);
    }
    mouse_cmd(0xF6);
    mouse_cmd(0xF4);
}

static PACKET: Mutex<([u8; 3], usize)> = Mutex::new(([0; 3], 0));

pub extern "x86-interrupt" fn mouse_handler(_f: InterruptStackFrame) {
    let b = unsafe { inb(0x60) };
    let mut p = PACKET.lock();
    let i = p.1;
    if i == 0 && b & 0x08 == 0 {
    } else {
        p.0[i] = b;
        p.1 = i + 1;
        if p.1 == 3 {
            p.1 = 0;
            let st = p.0[0];
            let dx = p.0[1] as i16 - if st & 0x10 != 0 { 256 } else { 0 };
            let dy = p.0[2] as i16 - if st & 0x20 != 0 { 256 } else { 0 };
            push(Event::Mouse {
                dx, dy: -dy, buttons: st & 7,
            });
        }
    }
    unsafe { PICS.lock().notify_end_of_interrupt(Irq::Mouse as u8); }
}

use crate::arch::{inb, inw, outb, outw};

const DATA: u16 = 0x1F0;
const SECCNT: u16 = 0x1F2;
const LBA_LO: u16 = 0x1F3;
const LBA_MID: u16 = 0x1F4;
const LBA_HI: u16 = 0x1F5;
const DRIVE: u16 = 0x1F6;
const STATUS: u16 = 0x1F7;
const ALT: u16 = 0x3F6;

fn delay() {
    for _ in 0..4 { unsafe { inb(ALT); } }
}

fn wait_ready() -> Result<(), ()> {
    unsafe {
        for _ in 0..1_000_000 {
            let s = inb(STATUS);
            if s == 0xFF { return Err(()); }
            if s & 0x01 != 0 || s & 0x20 != 0 { return Err(()); }
            if s & 0x80 == 0 && s & 0x08 != 0 { return Ok(()); }
        }
    }
    Err(())
}

fn setup(lba: u32) {
    unsafe {
        outb(DRIVE, 0xF0 | ((lba >> 24) & 0x0F) as u8);
        delay();
        outb(SECCNT, 1);
        outb(LBA_LO, lba as u8);
        outb(LBA_MID, (lba >> 8) as u8);
        outb(LBA_HI, (lba >> 16) as u8);
    }
}

pub fn read_sector(lba: u32, buf: &mut [u8; 512]) -> Result<(), ()> {
    setup(lba);
    unsafe { outb(STATUS, 0x20); }
    wait_ready()?;
    for i in 0..256 {
        let w = unsafe { inw(DATA) };
        buf[i * 2] = w as u8;
        buf[i * 2 + 1] = (w >> 8) as u8;
    }
    Ok(())
}

pub fn write_sector(lba: u32, buf: &[u8; 512]) -> Result<(), ()> {
    setup(lba);
    unsafe { outb(STATUS, 0x30); }
    wait_ready()?;
    for i in 0..256 {
        let w = buf[i * 2] as u16 | ((buf[i * 2 + 1] as u16) << 8);
        unsafe { outw(DATA, w); }
    }
    unsafe { outb(STATUS, 0xE7); }
    for _ in 0..1_000_000 {
        if unsafe { inb(STATUS) } & 0x80 == 0 { return Ok(()); }
    }
    Err(())
}

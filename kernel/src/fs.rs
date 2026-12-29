use crate::ata::{read_sector, write_sector};
use alloc::{string::String, vec::Vec};

const SLOTS: usize = 64;
const DIR_START: u32 = 1;
const DIR_SECTORS: u32 = 4;
const DATA_START: u32 = 8;
const SLOT_SECTORS: u32 = 32;
pub const MAX_FILE: usize = SLOT_SECTORS as usize * 512;

#[derive(Clone, Copy)]
struct Entry {
    name: [u8; 24],
    size: u32,
    used: bool,
}

const EMPTY: Entry = Entry { name: [0; 24], size: 0, used: false };

fn load_dir() -> Result<[Entry; SLOTS], ()> {
    let mut dir = [EMPTY; SLOTS];
    let mut buf = [0u8; 512];
    for s in 0..DIR_SECTORS {
        read_sector(DIR_START + s, &mut buf)?;
        for e in 0..16 {
            let o = e * 32;
            let i = s as usize * 16 + e;
            dir[i].name.copy_from_slice(&buf[o..o + 24]);
            dir[i].size = u32::from_le_bytes([buf[o + 24], buf[o + 25], buf[o + 26], buf[o + 27]]);
            dir[i].used = buf[o + 28] != 0;
        }
    }
    Ok(dir)
}

fn save_dir(dir: &[Entry; SLOTS]) -> Result<(), ()> {
    let mut buf = [0u8; 512];
    for s in 0..DIR_SECTORS {
        for e in 0..16 {
            let o = e * 32;
            let d = &dir[s as usize * 16 + e];
            buf[o..o + 24].copy_from_slice(&d.name);
            buf[o + 24..o + 28].copy_from_slice(&d.size.to_le_bytes());
            buf[o + 28] = d.used as u8;
        }
        write_sector(DIR_START + s, &buf)?;
    }
    Ok(())
}

pub fn init() -> Result<bool, ()> {
    let mut sb = [0u8; 512];
    read_sector(0, &mut sb)?;
    if &sb[0..4] == b"NOTE" {
        return Ok(true);
    }
    let mut fresh = [0u8; 512];
    fresh[0..4].copy_from_slice(b"NOTE");
    write_sector(0, &fresh)?;
    save_dir(&[EMPTY; SLOTS])?;
    Ok(false)
}

fn name_of(e: &Entry) -> String {
    let end = e.name.iter().position(|&b| b == 0).unwrap_or(24);
    String::from_utf8_lossy(&e.name[..end]).into_owned()
}

pub fn list() -> Vec<(usize, String)> {
    let mut out = Vec::new();
    if let Ok(dir) = load_dir() {
        for (i, e) in dir.iter().enumerate() {
            if e.used { out.push((i, name_of(e))); }
        }
    }
    out
}

pub fn read(slot: usize) -> Result<Vec<u8>, ()> {
    let dir = load_dir()?;
    if slot >= SLOTS || !dir[slot].used { return Err(()); }
    let size = dir[slot].size as usize;
    let mut out = Vec::with_capacity(size);
    let mut buf = [0u8; 512];
    let base = DATA_START + slot as u32 * SLOT_SECTORS;
    let mut i = 0;
    while out.len() < size {
        read_sector(base + i, &mut buf)?;
        let take = (size - out.len()).min(512);
        out.extend_from_slice(&buf[..take]);
        i += 1;
    }
    Ok(out)
}

pub fn write(name: &str, data: &[u8]) -> Result<usize, ()> {
    if data.len() > MAX_FILE { return Err(()); }
    let mut dir = load_dir()?;
    let mut nm = [0u8; 24];
    let n = name.len().min(23);
    nm[..n].copy_from_slice(&name.as_bytes()[..n]);
    let slot = dir.iter().position(|e| e.used && e.name == nm)
        .or_else(|| dir.iter().position(|e| !e.used))
        .ok_or(())?;
    let base = DATA_START + slot as u32 * SLOT_SECTORS;
    for (i, chunk) in data.chunks(512).enumerate() {
        let mut buf = [0u8; 512];
        buf[..chunk.len()].copy_from_slice(chunk);
        write_sector(base + i as u32, &buf)?;
    }
    dir[slot] = Entry { name: nm, size: data.len() as u32, used: true };
    save_dir(&dir)?;
    Ok(slot)
}

pub fn delete(slot: usize) -> Result<(), ()> {
    let mut dir = load_dir()?;
    if slot >= SLOTS { return Err(()); }
    dir[slot] = EMPTY;
    save_dir(&dir)
}

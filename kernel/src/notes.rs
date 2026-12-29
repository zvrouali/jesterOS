use alloc::{string::String, vec::Vec};
use pc_keyboard::{DecodedKey, KeyCode};
use crate::canvas::Canvas;
use crate::fs;
use crate::wm::App;

const SIDE_W: i32 = 140;

pub struct Notes {
    text: Vec<u8>,
    cursor: usize,
    list: Vec<(usize, String)>,
    selected: Option<usize>,
    status: String,
    disk: bool,
}

impl Notes {
    pub fn new(disk: bool) -> Self {
        let list = if disk { fs::list() } else { Vec::new() };
        let status = if disk {
            String::from("ready")
        } else {
            String::from("no disk: notes will not persist")
        };
        Notes { text: Vec::new(), cursor: 0, list, selected: None, status, disk }
    }

    fn title(&self) -> String {
        let first: Vec<u8> = self.text.iter().copied()
            .take_while(|&b| b != b'\n').take(23).collect();
        let s = String::from_utf8_lossy(&first).into_owned();
        if s.trim().is_empty() { String::from("untitled") } else { s }
    }

    fn save(&mut self) {
        if !self.disk { self.status = String::from("cannot save: no disk"); return; }
        let name = self.title();
        match fs::write(&name, &self.text) {
            Ok(slot) => {
                self.list = fs::list();
                self.selected = self.list.iter().position(|(s, _)| *s == slot);
                self.status = String::from("saved");
            }
            Err(_) => self.status = String::from("save failed"),
        }
    }

    fn open(&mut self, i: usize) {
        if let Some((slot, _)) = self.list.get(i) {
            match fs::read(*slot) {
                Ok(data) => {
                    self.text = data;
                    self.cursor = self.text.len();
                    self.selected = Some(i);
                    self.status = String::from("opened");
                }
                Err(_) => self.status = String::from("open failed"),
            }
        }
    }

    fn insert(&mut self, b: u8) {
        if self.text.len() < fs::MAX_FILE {
            self.text.insert(self.cursor, b);
            self.cursor += 1;
        }
    }
}

impl App for Notes {
    fn draw(&mut self, c: &mut Canvas) {
        c.rect(0, 0, c.w, c.h, 0x00_ff_ff_ff);
        c.rect(0, 0, SIDE_W as usize, c.h, 0x00_e8_e8_e8);
        for (i, (_, name)) in self.list.iter().enumerate() {
            let y = 4 + i as i32 * 16;
            if Some(i) == self.selected {
                c.rect(0, y - 3, SIDE_W as usize, 15, 0x00_b0_c8_f0);
            }
            c.text(6, y, name, 0);
        }
        c.rect(SIDE_W, 0, c.w - SIDE_W as usize, 24, 0x00_d0_d0_d0);
        c.text(SIDE_W + 10, 8, "[New]", 0);
        c.text(SIDE_W + 70, 8, "[Save]", 0);
        let cols = ((c.w as i32 - SIDE_W - 16) / 8) as usize;
        let (mut cx, mut cy) = (0usize, 0usize);
        let ox = SIDE_W + 8;
        let oy = 32;
        for i in 0..=self.text.len() {
            if cx == cols { cx = 0; cy += 1; }
            if i == self.cursor {
                c.rect(ox + cx as i32 * 8, oy + cy as i32 * 10, 2, 9, 0x00_c0_00_00);
            }
            if i == self.text.len() { break; }
            let b = self.text[i];
            if b == b'\n' { cx = 0; cy += 1; continue; }
            let s = [b];
            let ch = core::str::from_utf8(&s).unwrap_or("?");
            c.text(ox + cx as i32 * 8, oy + cy as i32 * 10, ch, 0);
            cx += 1;
        }
        c.rect(SIDE_W, c.h as i32 - 16, c.w - SIDE_W as usize, 16, 0x00_f0_f0_f0);
        c.text(SIDE_W + 8, c.h as i32 - 12, &self.status, 0x00_60_60_60);
    }

    fn on_key(&mut self, k: DecodedKey) {
        match k {
            DecodedKey::Unicode(ch) => match ch {
                '\u{8}' => {
                    if self.cursor > 0 {
                        self.text.remove(self.cursor - 1);
                        self.cursor -= 1;
                    }
                }
                '\u{7f}' => {
                    if self.cursor < self.text.len() { self.text.remove(self.cursor); }
                }
                '\n' | '\r' => self.insert(b'\n'),
                '\t' => { for _ in 0..4 { self.insert(b' '); } }
                c if c.is_ascii() && !c.is_ascii_control() => self.insert(c as u8),
                _ => {}
            },
            DecodedKey::RawKey(code) => match code {
                KeyCode::ArrowLeft => { if self.cursor > 0 { self.cursor -= 1; } }
                KeyCode::ArrowRight => { if self.cursor < self.text.len() { self.cursor += 1; } }
                KeyCode::F2 => self.save(),
                _ => {}
            },
        }
    }

    fn on_click(&mut self, x: i32, y: i32) {
        if x < SIDE_W {
            let row = ((y - 1) / 16).max(0) as usize;
            self.open(row);
        } else if y < 24 {
            if x >= SIDE_W + 10 && x < SIDE_W + 58 {
                self.text.clear();
                self.cursor = 0;
                self.selected = None;
                self.status = String::from("new note");
            } else if x >= SIDE_W + 70 && x < SIDE_W + 126 {
                self.save();
            }
        }
    }
}

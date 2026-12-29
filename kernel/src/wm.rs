use alloc::{boxed::Box, string::String, vec::Vec};
use pc_keyboard::DecodedKey;
use crate::canvas::Canvas;
use crate::input::Event;

pub trait App {
    fn draw(&mut self, c: &mut Canvas);
    fn on_key(&mut self, _k: DecodedKey) {}
    fn on_click(&mut self, _x: i32, _y: i32) {}
    fn on_tick(&mut self) {}
}

pub struct Window {
    pub x: i32,
    pub y: i32,
    pub title: String,
    pub canvas: Canvas,
    pub app: Box<dyn App>,
}

const TITLE_H: i32 = 20;
const BG: u32 = 0x00_30_40_60;

pub struct Wm {
    pub windows: Vec<Window>,
    mx: i32,
    my: i32,
    buttons: u8,
    drag: Option<(i32, i32)>,
    sw: i32,
    sh: i32,
}

impl Wm {
    pub fn new(sw: usize, sh: usize) -> Self {
        Wm { windows: Vec::new(), mx: sw as i32 / 2, my: sh as i32 / 2,
             buttons: 0, drag: None, sw: sw as i32, sh: sh as i32 }
    }

    pub fn open(&mut self, x: i32, y: i32, w: usize, h: usize, title: &str, app: Box<dyn App>) {
        self.windows.push(Window {
            x, y, title: String::from(title), canvas: Canvas::new(w, h), app,
        });
    }

    fn hit(&self, px: i32, py: i32) -> Option<usize> {
        for i in (0..self.windows.len()).rev() {
            let w = &self.windows[i];
            let ww = w.canvas.w as i32;
            let wh = w.canvas.h as i32;
            if px >= w.x && px < w.x + ww && py >= w.y - TITLE_H && py < w.y + wh {
                return Some(i);
            }
        }
        None
    }

    pub fn handle(&mut self, ev: Event) {
        match ev {
            Event::Key(k) => {
                if let Some(w) = self.windows.last_mut() {
                    w.app.on_key(k);
                }
            }
            Event::Mouse { dx, dy, buttons } => {
                self.mx = (self.mx + dx as i32).clamp(0, self.sw - 1);
                self.my = (self.my + dy as i32).clamp(0, self.sh - 1);
                let pressed = buttons & 1 != 0 && self.buttons & 1 == 0;
                let released = buttons & 1 == 0 && self.buttons & 1 != 0;
                self.buttons = buttons;

                if let Some((ox, oy)) = self.drag {
                    if let Some(w) = self.windows.last_mut() {
                        w.x = self.mx - ox;
                        w.y = self.my - oy;
                    }
                    if released { self.drag = None; }
                } else if pressed {
                    if let Some(i) = self.hit(self.mx, self.my) {
                        let win = self.windows.remove(i);
                        self.windows.push(win);
                        let w = self.windows.last_mut().unwrap();
                        if self.my < w.y {
                            let close_x = w.x + w.canvas.w as i32 - 18;
                            if self.mx >= close_x {
                                self.windows.pop();
                            } else {
                                self.drag = Some((self.mx - w.x, self.my - w.y));
                            }
                        } else {
                            w.app.on_click(self.mx - w.x, self.my - w.y);
                        }
                    }
                }
            }
        }
    }

    pub fn tick(&mut self) {
        for w in self.windows.iter_mut() {
            w.app.on_tick();
        }
    }

    pub fn draw(&mut self, screen: &mut Canvas) {
        screen.rect(0, 0, screen.w, screen.h, BG);
        let n = self.windows.len();
        for (i, w) in self.windows.iter_mut().enumerate() {
            w.app.draw(&mut w.canvas);
            let ww = w.canvas.w;
            let active = i + 1 == n;
            let bar = if active { 0x00_20_60_c0 } else { 0x00_60_60_60 };
            screen.rect(w.x, w.y - TITLE_H, ww, TITLE_H as usize, bar);
            screen.text(w.x + 6, w.y - TITLE_H + 6, &w.title, 0x00_ff_ff_ff);
            screen.text(w.x + ww as i32 - 14, w.y - TITLE_H + 6, "x", 0x00_ff_ff_ff);
            screen.blit(&w.canvas, w.x, w.y);
            screen.outline(w.x - 1, w.y - TITLE_H - 1, ww + 2, w.canvas.h + TITLE_H as usize + 2, 0);
        }
        for y in 0..12i32 {
            for x in 0..=(y / 2) {
                screen.put(self.mx + x, self.my + y, 0x00_ff_ff_ff);
            }
            screen.put(self.mx + y / 2 + 1, self.my + y, 0);
        }
    }
}

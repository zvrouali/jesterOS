use alloc::vec::Vec;
use crate::gfx::Screen;
use bootloader_api::info::PixelFormat;

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u32>,
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Self {
        Canvas { w, h, px: alloc::vec![0; w * h] }
    }

    pub fn put(&mut self, x: i32, y: i32, c: u32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.px[y as usize * self.w + x as usize] = c;
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: usize, h: usize, c: u32) {
        for yy in 0..h as i32 {
            for xx in 0..w as i32 {
                self.put(x + xx, y + yy, c);
            }
        }
    }

    pub fn outline(&mut self, x: i32, y: i32, w: usize, h: usize, c: u32) {
        self.rect(x, y, w, 1, c);
        self.rect(x, y + h as i32 - 1, w, 1, c);
        self.rect(x, y, 1, h, c);
        self.rect(x + w as i32 - 1, y, 1, h, c);
    }

    pub fn text(&mut self, x: i32, y: i32, s: &str, fg: u32) {
        use font8x8::legacy::BASIC_LEGACY;
        let mut cx = x;
        for ch in s.chars() {
            let i = if (ch as usize) < 128 { ch as usize } else { 63 };
            for (row, bits) in BASIC_LEGACY[i].iter().enumerate() {
                for col in 0..8 {
                    if bits & (1 << col) != 0 {
                        self.put(cx + col, y + row as i32, fg);
                    }
                }
            }
            cx += 8;
        }
    }

    pub fn blit(&mut self, src: &Canvas, dx: i32, dy: i32) {
        for sy in 0..src.h as i32 {
            let ty = dy + sy;
            if ty < 0 || ty as usize >= self.h { continue; }
            for sx in 0..src.w as i32 {
                let tx = dx + sx;
                if tx < 0 || tx as usize >= self.w { continue; }
                self.px[ty as usize * self.w + tx as usize] =
                    src.px[sy as usize * src.w + sx as usize];
            }
        }
    }
}

impl Screen {
    pub fn flip(&mut self, c: &Canvas) {
        let bpp = self.info.bytes_per_pixel;
        let stride = self.info.stride;
        let bgr = self.info.pixel_format == PixelFormat::Bgr;
        for y in 0..c.h.min(self.info.height) {
            for x in 0..c.w.min(self.info.width) {
                let p = c.px[y * c.w + x];
                let (r, g, b) = ((p >> 16) as u8, (p >> 8) as u8, p as u8);
                let off = (y * stride + x) * bpp;
                if bgr {
                    self.buf[off] = b; self.buf[off + 1] = g; self.buf[off + 2] = r;
                } else {
                    self.buf[off] = r; self.buf[off + 1] = g; self.buf[off + 2] = b;
                }
            }
        }
    }
}

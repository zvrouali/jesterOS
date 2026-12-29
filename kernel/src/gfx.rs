use bootloader_api::info::{FrameBufferInfo, PixelFormat};

#[derive(Clone, Copy, PartialEq)]
pub struct Color(pub u8, pub u8, pub u8);

pub struct Screen {
    pub buf: &'static mut [u8],
    pub info: FrameBufferInfo,
}

impl Screen {
    pub fn width(&self) -> usize { self.info.width }
    pub fn height(&self) -> usize { self.info.height }

    pub fn put_pixel(&mut self, x: usize, y: usize, c: Color) {
        if x >= self.info.width || y >= self.info.height {
            return;
        }
        let bpp = self.info.bytes_per_pixel;
        let off = (y * self.info.stride + x) * bpp;
        match self.info.pixel_format {
            PixelFormat::Rgb => {
                self.buf[off] = c.0;
                self.buf[off + 1] = c.1;
                self.buf[off + 2] = c.2;
            }
            PixelFormat::Bgr => {
                self.buf[off] = c.2;
                self.buf[off + 1] = c.1;
                self.buf[off + 2] = c.0;
            }
            _ => {
                let g = ((c.0 as u16 + c.1 as u16 + c.2 as u16) / 3) as u8;
                self.buf[off] = g;
            }
        }
    }

    pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, c: Color) {
        for yy in y..(y + h) {
            for xx in x..(x + w) {
                self.put_pixel(xx, yy, c);
            }
        }
    }

    pub fn draw_char(&mut self, x: usize, y: usize, ch: char, fg: Color, bg: Color) {
        use font8x8::legacy::BASIC_LEGACY;
        let idx = if (ch as usize) < 128 { ch as usize } else { b'?' as usize };
        let glyph = BASIC_LEGACY[idx];
        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..8 {
                let on = bits & (1 << col) != 0;
                self.put_pixel(x + col, y + row, if on { fg } else { bg });
            }
        }
    }

    pub fn draw_text(&mut self, x: usize, y: usize, s: &str, fg: Color, bg: Color) {
        let mut cx = x;
        for ch in s.chars() {
            self.draw_char(cx, y, ch, fg, bg);
            cx += 8;
        }
    }
}

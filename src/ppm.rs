use crate::math::Color;

pub struct PPMWriter {
    width: usize,
    height: usize,
}

impl PPMWriter {
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }

    pub fn write_header(&self) {
        println!("P3");
        println!("{} {}", self.width, self.height);
        println!("255");
    }

    pub fn write_pixel(&self, color: Color) {
        let (r, g, b) = color.to_rgb_bytes();
        println!("{} {} {}", r, g, b);
    }
}


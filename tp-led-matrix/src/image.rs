use super::gamma::gamma_correct;
// use core::mem::transmute;
use core::ops::Div;
use core::ops::Index;
use core::ops::IndexMut;
use core::ops::Mul;
use micromath::F32Ext as _;

//Color Structure
#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Image([Color; 64]);

//teb2a shil l _

impl Color {
    pub const RED: Color = Color { r: 255, g: 0, b: 0 };
    pub const GREEN: Color = Color { r: 0, g: 255, b: 0 };
    pub const BLUE: Color = Color { r: 0, g: 0, b: 255 };
    pub const BLACK: Color = Color { r: 0, g: 0, b: 0 };
    pub const WHITE: Color = Color {
        r: 255,
        g: 255,
        b: 255,
    };
    pub fn gamma_correct(&self) -> Self {
        Self {
            r: gamma_correct(self.r),
            g: gamma_correct(self.g),
            b: gamma_correct(self.b),
        }
    }
}

//let mut color = Color::RED;
//color = color * 0.5;
impl Mul<f32> for Color {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self::Output {
        let r: u8 = (((self.r as f32) * rhs).round() as u8).clamp(0, 255);
        let g: u8 = (((self.g as f32) * rhs).round() as u8).clamp(0, 255);
        let b: u8 = (((self.b as f32) * rhs).round() as u8).clamp(0, 255);
        Self { r, g, b }
    }
}

//let mut color = Color::default();
//color = color / 0.5;
impl Div<f32> for Color {
    type Output = Self;

    fn div(self, rhs: f32) -> Self {
        self * (1.0 / rhs)
    }
}

impl Image {
    // let image = Image::new_solid(Color::RED);
    pub const fn new_solid(color: Color) -> Self {
        Image([color; 64])
    }

    //let row_color : &[Color] = image.row(2);
    pub fn row(&self, row: usize) -> &[Color] {
        &self.0[8 * row..8 * row + 8]
    }

    // let image: Image = image.gradient(BLUE);
    pub fn gradient(color: Color) -> Self {
        let mut image: Image = Image::default();
        for row in 0..8 {
            for col in 0..8 {
                image[(row, col)] = color / (1.0 + (row as f32 * row as f32) + col as f32);
                //image[(row, col)] = color / (1.0 + (row as f32) + col as f32);
                // image[(row, col)] =
                //     color / (1.0 + 0.2 * (row as f32 * row as f32) + 0.3 * col as f32);
            }
        }
        image
    }
}

//let image = Image::Default ();
impl Default for Image {
    fn default() -> Self {
        Self::new_solid(Color::default())
    }
}

//let pixel = image[(2,3)];
impl Index<(usize, usize)> for Image {
    type Output = Color;
    fn index(&self, index: (usize, usize)) -> &Self::Output {
        // row = 2, column = 4
        //since indexing from zero, it is 8 + 8 + 4 = 20th element
        // a general rule :
        // if index starts at 0 : 8*(i) + j
        &self.0[8 * index.0 + index.1]
    }
}

//image[(2,3)] = Color::RED;
impl IndexMut<(usize, usize)> for Image {
    fn index_mut(&mut self, index: (usize, usize)) -> &mut Self::Output {
        let (row, column) = index;
        &mut self.0[8 * row + column]
    }
}
// used for serial communication: byte by byte
// let image: Image = Image::Default();
// let image_bytes: &[u8; 192] = image.as_ref();
impl AsRef<[u8; 192]> for Image {
    fn as_ref(&self) -> &[u8; 192] {
        unsafe { core::mem::transmute(self) }
    }
}
// used for serial communication: byte by byte
// let mut image = Image::new();
// let image_bytes = image.as_mut();
// image_bytes[0] = 255;
impl AsMut<[u8; 192]> for Image {
    fn as_mut(&mut self) -> &mut [u8; 192] {
        unsafe { core::mem::transmute(self) }
    }
}

#![no_std]
mod gamma;
mod image;
mod matrix;
pub use image::Color;
pub use image::Image;
pub use matrix::Matrix;

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

// #[cfg(test)]
// mod tests {
//     // use super::gamma::*;
//     use super::*;
//     #[test]
//     fn it_works() {
//         let result = add(2, 2);
//         assert_eq!(result, 4);
//     }
//     // pub fn testing_gamma() {
//     //     let mut x: u8;
//     //     x = gamma_correct(2);
//     //     assert_eq!(3, x);
//     // }
// }

#[allow(dead_code)]
use image::{DynamicImage, ImageResult};

// Our own crates
use crate::read_and_write::load_image;

#[allow(dead_code)]
///Loads an image from a path file, using the function from read_and_write
pub fn load_img(path: &str) -> ImageResult<DynamicImage> {
    load_image(path)
}

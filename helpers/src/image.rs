#[allow(dead_code)]
use image::{DynamicImage, GrayImage, ImageResult, RgbImage, imageops::FilterType};
// Our own crates
use crate::read_and_write::load_image;

#[allow(dead_code)]
///Loads an image from a path file, using the function from read_and_write
pub fn load_img(path: &str) -> ImageResult<DynamicImage> {
    load_image(path)
}



////////////////
// Colorspaces
////////////////

///Turn a dynamic image to grayscale, but keep it as a dynamic image
pub fn to_grayscale(res: ImageResult<DynamicImage>) -> ImageResult<DynamicImage> {
    let img = res?; // ? is a wrapper. if Ok(value), assigns to img, otherwise, we return error
    Ok(img.grayscale()) // Keeps it as a DynamicImage (Luma8 internally)
}

///Turn a dynamic image to grayscale buffer
pub fn to_grayscale_buffer(res: ImageResult<DynamicImage>) -> ImageResult<GrayImage> {
    res.map(|img| img.to_luma8())
}

/// Turn rgb to bgr or otherwise, by swapping the pixels
pub fn rgb_to_bgr(res: ImageResult<DynamicImage>) -> ImageResult<RgbImage> {
    let mut rgb_img = res?.to_rgb8();
    for pixel in rgb_img.pixels_mut() {
        pixel.0.swap(0, 2); // Swap R pixels with B pixels
    }
    Ok(rgb_img)
}

/// Convert ImageResult<DynamicImage> to (width, height, HSV pixels)
pub fn image_to_hsv(res: ImageResult<DynamicImage>) -> ImageResult<(u32, u32, Vec<[f32; 3]>)> {
    let rgb = res?.to_rgb8();
    let (w, h) = rgb.dimensions();
    let hsv_pixels = rgb.pixels().map(|p| rgb_to_hsv(p.0)).collect();
    Ok((w, h, hsv_pixels))
}

/// Convert (width, height, HSV pixels) back to RgbImage
pub fn hsv_to_image(width: u32, height: u32, hsv_pixels: &[[f32; 3]]) -> RgbImage {
    let mut rgb = RgbImage::new(width, height);
    for (pixel, &hsv) in rgb.pixels_mut().zip(hsv_pixels.iter()) {
        pixel.0 = hsv_to_rgb(hsv);
    }
    rgb
}


/// Turn RGB to HSV color space
pub fn rgb_to_hsv(rgb: [u8; 3]) -> [f32; 3] {
    let r = rgb[0] as f32 / 255.0;
    let g = rgb[1] as f32 / 255.0;
    let b = rgb[2] as f32 / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let h = if delta == 0.0 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if max == g {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };

    let s = if max == 0.0 { 0.0 } else { delta / max };
    let v = max;

    [h, s, v]
}

/// Turn HSV to RGB
pub fn hsv_to_rgb(hsv: [f32; 3]) -> [u8; 3] {
    let h = hsv[0].rem_euclid(360.0);
    let s = hsv[1].clamp(0.0, 1.0);
    let v = hsv[2].clamp(0.0, 1.0);

    let c = v * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = v - c;

    let (r1, g1, b1) = match h as u32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    [
        ((r1 + m) * 255.0).round() as u8,
        ((g1 + m) * 255.0).round() as u8,
        ((b1 + m) * 255.0).round() as u8,
    ]
}


////////////////////
// Resizing
////////////////////

/// Resize image while keeping aspect ratio
pub fn resize_fit(res: ImageResult<DynamicImage>, width: u32, height: u32) -> ImageResult<DynamicImage> {
    let img = res?;
    Ok(img.resize(width, height, FilterType::Lanczos3))
}

/// Resize image while ignoring aspect ratio (stretches/squishes to exact dimensions)
pub fn resize_exact(res: ImageResult<DynamicImage>, width: u32, height: u32) -> ImageResult<DynamicImage> {
    let img = res?;
    Ok(img.resize_exact(width, height, FilterType::Lanczos3))
}

/// Keep aspect ratio and crop (fills exact dimensions, like CSS object-fit: cover)
pub fn resize_crop(res: ImageResult<DynamicImage>, width: u32, height: u32) -> ImageResult<DynamicImage> {
    let img = res?;
    Ok(img.resize_to_fill(width, height, FilterType::Lanczos3))
}




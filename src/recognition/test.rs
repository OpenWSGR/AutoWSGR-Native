use ::image::{DynamicImage, ImageReader};

use super::WrappedPixels;
use super::image::BGRImage;
use super::locator::*;
use super::recognize_map::*;
struct ImageWrapper {
    width: usize,
    height: usize,
    channels: usize,
    pixels: Vec<u8>,
}
fn bgr_wrapper(image: &DynamicImage) -> ImageWrapper {
    let width = image.width() as usize;
    let height = image.height() as usize;
    let mut pixels = image.to_rgb8().into_raw();
    for i in 0..width {
        for j in 0..height {
            let index = (j * width + i) * 3;
            let r = pixels[index];
            let g = pixels[index + 1];
            let b = pixels[index + 2];
            pixels[index] = b;
            pixels[index + 1] = g;
            pixels[index + 2] = r;
        }
    }
    ImageWrapper {
        width,
        height,
        channels: 3,
        pixels,
    }
}
fn to_bgr_image(image: &ImageWrapper) -> BGRImage<'_> {
    BGRImage::from_wrapped_pixels(WrappedPixels {
        width: image.width,
        height: image.height,
        channels: image.channels,
        pixels: &image.pixels,
    })
}
#[test]
fn test_locator() {
    for (i, expected) in [(1, [1, 26]), (2, [1, 25]), (3, [346, 374])] {
        let image = ImageReader::open(format!("tests/locator/{i}.png"))
            .unwrap()
            .decode()
            .unwrap();
        let image = bgr_wrapper(&image);
        let image = to_bgr_image(&image);
        assert_eq!(locate(&image), [expected], "locator fixture {i}");
    }
}

#[test]
fn map_ignores_empty_crops_and_single_row_noise() {
    let mut image = image::RgbImage::new(40, 80);
    let read = |image: &image::RgbImage| {
        let wrapped = bgr_wrapper(&DynamicImage::ImageRgb8(image.clone()));
        recognize_map(&to_bgr_image(&wrapped))
    };
    assert_eq!(read(&image), '\0');
    for x in 2..8 {
        image.put_pixel(x, 5, image::Rgb([225; 3]));
    }
    assert_eq!(read(&image), '\0');
    for y in 20..50 {
        for x in 10..16 {
            image.put_pixel(x, y, image::Rgb([225; 3]));
        }
    }
    assert_eq!(read(&image), 'I');
}

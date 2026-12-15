#![allow(unused_imports)]
extern crate image;
use ::image::{DynamicImage, ImageReader};

use super::WrappedPixels;
use super::image::BGRImage;
use super::locator::*;
use super::recognize_enemy;
use super::recognize_enemy::character_image::CharacterImage;
use super::recognize_enemy::templates;
use super::recognize_enemy::*;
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
    for i in 1..=2 {
        let image = ImageReader::open(format!("tests/locator/{i}.png"))
            .unwrap()
            .decode()
            .unwrap();
        let image = bgr_wrapper(&image);
        let image = to_bgr_image(&image);
        let result = locate(&image);
        println!("{result:?}");
    }
}

fn gray_wrapper(image: &DynamicImage) -> ImageWrapper {
    let width = image.width() as usize;
    let height = image.height() as usize;
    let pixels = image.to_luma8().into_raw();
    ImageWrapper {
        width,
        height,
        channels: 1,
        pixels,
    }
}
fn to_character_image(image: &ImageWrapper) -> CharacterImage {
    CharacterImage::from_wrapped_pixels(WrappedPixels {
        width: image.width,
        height: image.height,
        channels: image.channels,
        pixels: &image.pixels,
    })
}

#[test]
fn test_recognize_enemy() {
    let mut images = Vec::new();
    let mut names = Vec::new();
    walkdir::WalkDir::new("tests/recognize_enemy")
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .for_each(|e| {
            let image = ImageReader::open(e.path()).unwrap().decode().unwrap();
            let image = gray_wrapper(&image);
            let image = to_character_image(&image);
            images.push(image);
            names.push(e.file_name().to_string_lossy().to_string());
        });
    println!(
        "Loaded {} templates",
        recognize_enemy::templates::TEMPLATES.len()
    );
    for (i, template) in recognize_enemy::templates::TEMPLATES.iter().enumerate() {
        println!("Template {i}: {}", template.ship_type.as_chinese());
    }
    let result = recognize_enemy::recognize_enemy(&images);

    //match result with names
    for (r, n) in result.iter().zip(names.iter()) {
        println!("{} {} - {n}", r.as_chinese(), r.as_english());
    }
}

#[test]
fn enemy_templates_preserve_protocol_codes() {
    let images = ["大巡", "导战", "补给"].map(|label| {
        let image = image::open(format!("TemplateData/{label}0.png")).unwrap();
        to_character_image(&gray_wrapper(&image))
    });
    let result = recognize_enemy::recognize_enemy(&images);
    let codes: Vec<_> = result.iter().map(|kind| kind.as_english()).collect();
    assert_eq!(codes, ["BG", "BBG", "AP"]);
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

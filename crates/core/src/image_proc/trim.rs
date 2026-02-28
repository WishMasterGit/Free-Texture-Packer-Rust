use image::DynamicImage;

use crate::packer::types::Rect;

/// Width and height of the 1×1 fallback crop for fully-transparent images.
const MIN_TRIM_SIZE: u32 = 1;

pub fn compute_trim(img: &DynamicImage, threshold: u8) -> (Option<DynamicImage>, Rect) {
    let rgba = img.to_rgba8();
    let width = rgba.width();
    let height = rgba.height();

    let mut min_x = width;
    let mut max_x = 0u32;
    let mut min_y = height;
    let mut max_y = 0u32;
    let mut found = false;

    for y in 0..height {
        for x in 0..width {
            let pixel = rgba.get_pixel(x, y);
            if pixel[3] > threshold {
                if x < min_x {
                    min_x = x;
                }
                if x > max_x {
                    max_x = x;
                }
                if y < min_y {
                    min_y = y;
                }
                if y > max_y {
                    max_y = y;
                }
                found = true;
            }
        }
    }

    if !found {
        // Fully transparent — return a minimal 1×1 crop so downstream code
        // always has a valid image to work with.
        let trim_rect = Rect {
            x: 0,
            y: 0,
            w: MIN_TRIM_SIZE,
            h: MIN_TRIM_SIZE,
        };
        let cropped = img.crop_imm(0, 0, MIN_TRIM_SIZE, MIN_TRIM_SIZE);
        return (
            Some(DynamicImage::ImageRgba8(cropped.to_rgba8())),
            trim_rect,
        );
    }

    let trim_x = min_x as i32;
    let trim_y = min_y as i32;
    let trim_w = max_x - min_x + MIN_TRIM_SIZE;
    let trim_h = max_y - min_y + MIN_TRIM_SIZE;

    // If trim rect equals the full image, no trimming is needed.
    if trim_x == 0 && trim_y == 0 && trim_w == width && trim_h == height {
        return (
            None,
            Rect {
                x: 0,
                y: 0,
                w: width,
                h: height,
            },
        );
    }

    let cropped = img.crop_imm(min_x, min_y, trim_w, trim_h);
    let trim_rect = Rect {
        x: trim_x,
        y: trim_y,
        w: trim_w,
        h: trim_h,
    };

    (
        Some(DynamicImage::ImageRgba8(cropped.to_rgba8())),
        trim_rect,
    )
}

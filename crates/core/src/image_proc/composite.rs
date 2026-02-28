use image::{DynamicImage, RgbaImage};

use crate::packer::types::{PackerSettings, Rect, SpriteEntry};

pub fn composite_atlas(
    placed: &[(&SpriteEntry, &Rect, bool)],
    settings: &PackerSettings,
    w: u32,
    h: u32,
) -> DynamicImage {
    let mut canvas = RgbaImage::new(w, h);

    for (sprite, rect, rotated) in placed {
        let img = sprite.effective_image();
        let img_rgba = img.to_rgba8();

        let draw_img = if *rotated {
            image::imageops::rotate90(&img_rgba)
        } else {
            img_rgba.clone()
        };

        if settings.extrude > 0 {
            extrude_and_overlay(&mut canvas, &draw_img, rect, settings.extrude);
        } else {
            copy_pixels(&mut canvas, &draw_img, rect, w, h);
        }
    }

    DynamicImage::ImageRgba8(canvas)
}

fn copy_pixels(canvas: &mut RgbaImage, src: &RgbaImage, rect: &Rect, canvas_w: u32, canvas_h: u32) {
    let src_w = src.width().min(rect.w);
    let src_h = src.height().min(rect.h);
    for py in 0..src_h {
        for px in 0..src_w {
            let dst_x = rect.x as u32 + px;
            let dst_y = rect.y as u32 + py;
            if dst_x < canvas_w && dst_y < canvas_h {
                canvas.put_pixel(dst_x, dst_y, *src.get_pixel(px, py));
            }
        }
    }
}

fn extrude_and_overlay(canvas: &mut RgbaImage, img: &RgbaImage, rect: &Rect, extrude: u32) {
    let cw = canvas.width();
    let ch = canvas.height();
    let iw = img.width();
    let ih = img.height();

    // Place main image
    copy_pixels(canvas, img, rect, cw, ch);

    let ext = extrude as i32;
    let dx = rect.x;
    let dy = rect.y;

    // Top edge — replicate row 0 upward
    for e in 1..=ext {
        for px in 0..iw {
            let pixel = *img.get_pixel(px, 0);
            let cdx = (dx + px as i32) as u32;
            let cdy_signed = dy - e;
            if cdy_signed >= 0 && cdx < cw && (cdy_signed as u32) < ch {
                canvas.put_pixel(cdx, cdy_signed as u32, pixel);
            }
        }
    }

    // Bottom edge — replicate last row downward
    for e in 1..=ext {
        for px in 0..iw {
            let pixel = *img.get_pixel(px, ih - 1);
            let cdx = (dx + px as i32) as u32;
            let cdy = dy as u32 + ih - 1 + e as u32;
            if cdx < cw && cdy < ch {
                canvas.put_pixel(cdx, cdy, pixel);
            }
        }
    }

    // Left edge — replicate column 0 leftward
    for e in 1..=ext {
        for py in 0..ih {
            let pixel = *img.get_pixel(0, py);
            let cdx_signed = dx - e;
            let cdy = (dy + py as i32) as u32;
            if cdx_signed >= 0 && (cdx_signed as u32) < cw && cdy < ch {
                canvas.put_pixel(cdx_signed as u32, cdy, pixel);
            }
        }
    }

    // Right edge — replicate last column rightward
    for e in 1..=ext {
        for py in 0..ih {
            let pixel = *img.get_pixel(iw - 1, py);
            let cdx = dx as u32 + iw - 1 + e as u32;
            let cdy = (dy + py as i32) as u32;
            if cdx < cw && cdy < ch {
                canvas.put_pixel(cdx, cdy, pixel);
            }
        }
    }
}

use anyhow::Result;
use image::imageops::FilterType;
use std::path::Path;

use crate::image_proc::trim::compute_trim;
use crate::packer::types::{ImageFilter, PackerSettings, Rect, ScaleMethod, SpriteEntry};

pub fn load_sprite(path: &Path, settings: &PackerSettings) -> Result<SpriteEntry> {
    let mut img = image::open(path)?;

    let name = derive_name(path, settings);

    // Apply filter
    if settings.filter != ImageFilter::None {
        img = match settings.filter {
            ImageFilter::Grayscale => img.grayscale(),
            ImageFilter::Mask => {
                let mut rgba = img.to_rgba8();
                for pixel in rgba.pixels_mut() {
                    let a = pixel[3];
                    *pixel = image::Rgba([255, 255, 255, a]);
                }
                image::DynamicImage::ImageRgba8(rgba)
            }
            ImageFilter::None => img,
        };
    }

    // Apply scale
    #[allow(clippy::float_cmp)]
    if settings.scale != 1.0 {
        let filter_type = match settings.scale_method {
            ScaleMethod::NearestNeighbor => FilterType::Nearest,
            ScaleMethod::Bilinear => FilterType::Triangle,
            ScaleMethod::Hermite => FilterType::CatmullRom,
            ScaleMethod::Bezier => FilterType::Lanczos3,
        };
        let new_w = (img.width() as f32 * settings.scale).round() as u32;
        let new_h = (img.height() as f32 * settings.scale).round() as u32;
        img = img.resize_exact(new_w, new_h, filter_type);
    }

    let (trimmed_image, trim_rect) = if settings.allow_trim {
        compute_trim(&img, settings.alpha_threshold)
    } else {
        let (w, h) = (img.width(), img.height());
        (None, Rect { x: 0, y: 0, w, h })
    };

    Ok(SpriteEntry {
        path: path.to_path_buf(),
        name,
        original_image: img,
        trimmed_image,
        trim_rect,
    })
}

fn derive_name(path: &Path, settings: &PackerSettings) -> String {
    let file_name = if settings.remove_file_extension {
        path.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string()
    } else {
        path.file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string()
    };

    if settings.prepend_folder_name {
        if let Some(parent) = path.parent() {
            if let Some(folder) = parent.file_name().and_then(|s| s.to_str()) {
                return format!("{}/{}", folder, file_name);
            }
        }
    }

    file_name
}

#![allow(dead_code)]

use free_texture_packer_core::packer::types::{
    Atlas, ExportFormat, MaxRectsMethod, PackedSprite, PackerSettings, Rect, Size, SpriteEntry,
    TextureFormat, TrimMode,
};
use image::{DynamicImage, RgbaImage};
use std::path::PathBuf;

// ─── Image helpers ────────────────────────────────────────────────────────────

/// Create a solid-colour RGBA image.
pub fn solid_rgba(w: u32, h: u32, color: [u8; 4]) -> DynamicImage {
    let mut img = RgbaImage::new(w, h);
    for pixel in img.pixels_mut() {
        *pixel = image::Rgba(color);
    }
    DynamicImage::ImageRgba8(img)
}

/// Create a transparent image with a single opaque pixel at (px, py).
pub fn single_pixel(w: u32, h: u32, px: u32, py: u32, color: [u8; 4]) -> DynamicImage {
    let mut img = RgbaImage::new(w, h);
    img.put_pixel(px, py, image::Rgba(color));
    DynamicImage::ImageRgba8(img)
}

// ─── SpriteEntry helpers ─────────────────────────────────────────────────────

pub fn make_sprite(name: &str, image: DynamicImage) -> SpriteEntry {
    let (w, h) = (image.width(), image.height());
    SpriteEntry {
        path: PathBuf::from(format!("{}.png", name)),
        name: name.to_string(),
        original_image: image,
        trimmed_image: None,
        trim_rect: Rect { x: 0, y: 0, w, h },
    }
}

pub fn make_sprite_trimmed(
    name: &str,
    original: DynamicImage,
    trimmed: DynamicImage,
    trim_rect: Rect,
) -> SpriteEntry {
    SpriteEntry {
        path: PathBuf::from(format!("{}.png", name)),
        name: name.to_string(),
        original_image: original,
        trimmed_image: Some(trimmed),
        trim_rect,
    }
}

// ─── Atlas helpers ────────────────────────────────────────────────────────────

pub fn make_packed_sprite(name: &str, x: i32, y: i32, w: u32, h: u32) -> PackedSprite {
    PackedSprite {
        name: name.to_string(),
        frame: Rect { x, y, w, h },
        source_size: Size { w, h },
        sprite_source_size: Rect { x: 0, y: 0, w, h },
        rotated: false,
        trimmed: false,
        duplicate_of: None,
    }
}

pub fn make_atlas(sprites: Vec<PackedSprite>, w: u32, h: u32) -> Atlas {
    Atlas {
        image: solid_rgba(w, h, [0, 0, 0, 0]),
        sprites,
        page: 0,
        width: w,
        height: h,
    }
}

pub fn make_atlas_page(sprites: Vec<PackedSprite>, w: u32, h: u32, page: usize) -> Atlas {
    Atlas {
        image: solid_rgba(w, h, [0, 0, 0, 0]),
        sprites,
        page,
        width: w,
        height: h,
    }
}

// ─── Settings presets ─────────────────────────────────────────────────────────

/// Minimal settings: no padding, no trim, no power-of-two, no dedup.
pub fn bare_settings() -> PackerSettings {
    PackerSettings {
        output_name: "atlas".to_string(),
        output_dir: ".".to_string(),
        max_width: 4096,
        max_height: 4096,
        fixed_size: false,
        power_of_two: false,
        allow_rotation: false,
        padding: 0,
        extrude: 0,
        allow_trim: false,
        trim_mode: TrimMode::Trim,
        alpha_threshold: 0,
        detect_identical: false,
        remove_file_extension: true,
        prepend_folder_name: false,
        method: MaxRectsMethod::BestShortSideFit,
        export_format: ExportFormat::JsonHash,
        texture_format: TextureFormat::Png,
        scale: 1.0,
        scale_method: free_texture_packer_core::packer::types::ScaleMethod::NearestNeighbor,
        filter: free_texture_packer_core::packer::types::ImageFilter::None,
        compress: false,
        compress_quality: 80,
    }
}

/// Default settings as in the application.
pub fn default_settings() -> PackerSettings {
    PackerSettings::default()
}

// ─── Geometry helpers ─────────────────────────────────────────────────────────

pub fn rects_overlap(a: &Rect, b: &Rect) -> bool {
    a.x < b.x + b.w as i32
        && a.x + a.w as i32 > b.x
        && a.y < b.y + b.h as i32
        && a.y + a.h as i32 > b.y
}

pub fn rect_within(r: &Rect, bw: u32, bh: u32) -> bool {
    r.x >= 0 && r.y >= 0 && r.x + r.w as i32 <= bw as i32 && r.y + r.h as i32 <= bh as i32
}

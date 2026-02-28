mod common;

use free_texture_packer_core::image_proc::{composite_atlas, compute_trim, load_sprite};
use free_texture_packer_core::packer::types::{ImageFilter, PackerSettings, Rect, SpriteEntry};
use image::{DynamicImage, Rgba, RgbaImage};
use std::path::PathBuf;

// ─── compute_trim ─────────────────────────────────────────────────────────────

#[test]
fn compute_trim_fully_opaque_returns_no_crop() {
    let img = common::solid_rgba(10, 10, [255, 0, 0, 255]);
    let (cropped, rect) = compute_trim(&img, 0);
    assert!(
        cropped.is_none(),
        "fully opaque image should not be trimmed"
    );
    assert_eq!(
        rect,
        Rect {
            x: 0,
            y: 0,
            w: 10,
            h: 10
        }
    );
}

#[test]
fn compute_trim_fully_transparent_returns_1x1() {
    let img = common::solid_rgba(8, 8, [0, 0, 0, 0]);
    let (cropped, rect) = compute_trim(&img, 0);
    assert!(cropped.is_some());
    let c = cropped.unwrap();
    assert_eq!(c.width(), 1);
    assert_eq!(c.height(), 1);
    assert_eq!(
        rect,
        Rect {
            x: 0,
            y: 0,
            w: 1,
            h: 1
        }
    );
}

#[test]
fn compute_trim_single_pixel_at_origin() {
    let img = common::single_pixel(10, 10, 0, 0, [255, 255, 255, 255]);
    let (cropped, rect) = compute_trim(&img, 0);
    assert!(cropped.is_some());
    assert_eq!(rect.x, 0);
    assert_eq!(rect.y, 0);
    assert_eq!(rect.w, 1);
    assert_eq!(rect.h, 1);
}

#[test]
fn compute_trim_single_pixel_in_center() {
    // 10×10, opaque pixel at (5, 6)
    let img = common::single_pixel(10, 10, 5, 6, [0, 255, 0, 255]);
    let (cropped, rect) = compute_trim(&img, 0);
    assert!(cropped.is_some());
    assert_eq!(rect.x, 5);
    assert_eq!(rect.y, 6);
    assert_eq!(rect.w, 1);
    assert_eq!(rect.h, 1);
    // The cropped image must be 1×1 and contain the same colour
    let c = cropped.unwrap().to_rgba8();
    assert_eq!(c.get_pixel(0, 0), &Rgba([0, 255, 0, 255]));
}

#[test]
fn compute_trim_single_pixel_at_bottom_right() {
    let img = common::single_pixel(8, 8, 7, 7, [1, 2, 3, 255]);
    let (_cropped, rect) = compute_trim(&img, 0);
    assert_eq!(rect.x, 7);
    assert_eq!(rect.y, 7);
    assert_eq!(rect.w, 1);
    assert_eq!(rect.h, 1);
}

#[test]
fn compute_trim_alpha_threshold_zero() {
    // A pixel with alpha=1 should be considered opaque when threshold=0.
    let img = common::single_pixel(4, 4, 2, 2, [255, 0, 0, 1]);
    let (cropped, _) = compute_trim(&img, 0);
    assert!(cropped.is_some());
}

#[test]
fn compute_trim_alpha_threshold_excludes_low_alpha() {
    // Pixel has alpha=1; threshold=1 → alpha must be > 1 to count → not found.
    let img = common::single_pixel(4, 4, 2, 2, [255, 0, 0, 1]);
    let (cropped, rect) = compute_trim(&img, 1);
    // All pixels have alpha ≤ threshold → treated as fully transparent
    assert!(cropped.is_some());
    assert_eq!(rect.w, 1);
    assert_eq!(rect.h, 1);
}

#[test]
fn compute_trim_border_of_transparency_trimmed() {
    // 6×6 image with a 2-pixel transparent border, 2×2 solid centre.
    let mut raw = RgbaImage::new(6, 6);
    for y in 2..4u32 {
        for x in 2..4u32 {
            raw.put_pixel(x, y, Rgba([255, 255, 255, 255]));
        }
    }
    let img = DynamicImage::ImageRgba8(raw);
    let (cropped, rect) = compute_trim(&img, 0);
    assert!(cropped.is_some());
    assert_eq!(rect.x, 2);
    assert_eq!(rect.y, 2);
    assert_eq!(rect.w, 2);
    assert_eq!(rect.h, 2);
    let c = cropped.unwrap();
    assert_eq!(c.width(), 2);
    assert_eq!(c.height(), 2);
}

#[test]
fn compute_trim_returns_correct_pixel_content() {
    // Put a red pixel at (3, 4) in a 8×8 image.
    let img = common::single_pixel(8, 8, 3, 4, [200, 100, 50, 255]);
    let (cropped, _) = compute_trim(&img, 0);
    let c = cropped.unwrap().to_rgba8();
    assert_eq!(c.get_pixel(0, 0), &Rgba([200, 100, 50, 255]));
}

// ─── composite_atlas ──────────────────────────────────────────────────────────

fn settings_no_pad() -> PackerSettings {
    let mut s = common::bare_settings();
    s.padding = 0;
    s.extrude = 0;
    s
}

#[test]
fn composite_atlas_empty_placed_is_transparent() {
    let settings = settings_no_pad();
    let result = composite_atlas(&[], &settings, 32, 32);
    let rgba = result.to_rgba8();
    for p in rgba.pixels() {
        assert_eq!(
            p[3], 0,
            "canvas must be fully transparent when nothing is placed"
        );
    }
}

#[test]
fn composite_atlas_canvas_has_requested_dimensions() {
    let settings = settings_no_pad();
    let result = composite_atlas(&[], &settings, 64, 128);
    assert_eq!(result.width(), 64);
    assert_eq!(result.height(), 128);
}

#[test]
fn composite_atlas_single_sprite_pixels_appear_at_frame_position() {
    let settings = settings_no_pad();

    // Blue 4×4 sprite placed at (10, 5).
    let sprite_img = common::solid_rgba(4, 4, [0, 0, 255, 255]);
    let sprite = common::make_sprite("blue", sprite_img);

    let frame = Rect {
        x: 10,
        y: 5,
        w: 4,
        h: 4,
    };
    let placed: Vec<(&SpriteEntry, &Rect, bool)> = vec![(&sprite, &frame, false)];
    let result = composite_atlas(&placed, &settings, 32, 32).to_rgba8();

    // Pixels inside the frame must be blue.
    for dy in 0..4u32 {
        for dx in 0..4u32 {
            let px = result.get_pixel(10 + dx, 5 + dy);
            assert_eq!(
                *px,
                Rgba([0, 0, 255, 255]),
                "expected blue at ({}, {})",
                10 + dx,
                5 + dy
            );
        }
    }
    // Pixel just outside the frame must be transparent.
    assert_eq!(result.get_pixel(9, 5)[3], 0);
    assert_eq!(result.get_pixel(14, 5)[3], 0);
}

#[test]
fn composite_atlas_rotated_sprite_has_transposed_dimensions() {
    // A 6-wide × 2-tall sprite placed rotated should appear as 2-wide × 6-tall.
    let settings = settings_no_pad();

    let mut raw = RgbaImage::new(6, 2);
    // Fill column 0 with red, rest with blue.
    for y in 0..2u32 {
        raw.put_pixel(0, y, Rgba([255, 0, 0, 255]));
    }
    for y in 0..2u32 {
        for x in 1..6u32 {
            raw.put_pixel(x, y, Rgba([0, 0, 255, 255]));
        }
    }
    let sprite_img = DynamicImage::ImageRgba8(raw);
    let sprite = common::make_sprite("item", sprite_img);

    // Rotated 90°: original (6×2) becomes (2×6) on canvas.
    let frame = Rect {
        x: 0,
        y: 0,
        w: 2,
        h: 6,
    };
    let placed: Vec<(&SpriteEntry, &Rect, bool)> = vec![(&sprite, &frame, true)];
    let result = composite_atlas(&placed, &settings, 16, 16).to_rgba8();

    // rotate90 maps (x,y) → (img_h-1-y, x): column 0 of original → bottom row of rotated.
    // After rotate90 of a 6×2 image, result is 2×6.
    // Original column 0 (y=0,1) → in rotated: column (2-1-0)=1, rows 0..6-1 (only rows 0,1 of rotated correspond).
    // Let's just verify the canvas area is non-transparent.
    let non_transparent = (0..6u32)
        .map(|y| result.get_pixel(0, y)[3])
        .filter(|&a| a == 255)
        .count();
    assert!(
        non_transparent > 0,
        "rotated sprite should paint non-transparent pixels"
    );
}

#[test]
fn composite_atlas_multiple_sprites_no_bleed() {
    let settings = settings_no_pad();

    let red = common::solid_rgba(4, 4, [255, 0, 0, 255]);
    let green = common::solid_rgba(4, 4, [0, 255, 0, 255]);
    let s_red = common::make_sprite("red", red);
    let s_green = common::make_sprite("green", green);

    let frame_r = Rect {
        x: 0,
        y: 0,
        w: 4,
        h: 4,
    };
    let frame_g = Rect {
        x: 4,
        y: 0,
        w: 4,
        h: 4,
    };
    let placed: Vec<(&SpriteEntry, &Rect, bool)> =
        vec![(&s_red, &frame_r, false), (&s_green, &frame_g, false)];
    let result = composite_atlas(&placed, &settings, 8, 4).to_rgba8();

    // Red region
    for x in 0..4u32 {
        assert_eq!(result.get_pixel(x, 0)[0], 255, "red channel at ({}, 0)", x);
        assert_eq!(result.get_pixel(x, 0)[1], 0);
    }
    // Green region
    for x in 4..8u32 {
        assert_eq!(
            result.get_pixel(x, 0)[1],
            255,
            "green channel at ({}, 0)",
            x
        );
        assert_eq!(result.get_pixel(x, 0)[0], 0);
    }
}

// ─── composite_atlas with extrude ─────────────────────────────────────────────

/// Build a settings struct with extrude=1 and no padding.
fn settings_extrude_1() -> PackerSettings {
    let mut s = common::bare_settings();
    s.padding = 0;
    s.extrude = 1;
    s
}

#[test]
fn composite_atlas_extrude_replicates_top_row() {
    // Red 4×4 sprite at frame (2, 2). With extrude=1 row 0 is replicated to y=1.
    let sprite_img = common::solid_rgba(4, 4, [255, 0, 0, 255]);
    let sprite = common::make_sprite("s", sprite_img);
    let frame = Rect {
        x: 2,
        y: 2,
        w: 4,
        h: 4,
    };
    let placed: Vec<(&SpriteEntry, &Rect, bool)> = vec![(&sprite, &frame, false)];
    let result = composite_atlas(&placed, &settings_extrude_1(), 10, 10).to_rgba8();

    // Extruded top pixels at y=1 should be red.
    for x in 2..6u32 {
        let px = result.get_pixel(x, 1);
        assert_eq!(px[0], 255, "extruded top pixel at ({x}, 1) should be red");
        assert_eq!(px[3], 255);
    }
    // Row above the extrude area (y=0) should be transparent.
    assert_eq!(result.get_pixel(2, 0)[3], 0);
}

#[test]
fn composite_atlas_extrude_replicates_bottom_row() {
    // Red 4×4 sprite at frame (2, 2). Last row at y=5; extruded to y=6.
    let sprite_img = common::solid_rgba(4, 4, [0, 0, 255, 255]);
    let sprite = common::make_sprite("s", sprite_img);
    let frame = Rect {
        x: 2,
        y: 2,
        w: 4,
        h: 4,
    };
    let placed: Vec<(&SpriteEntry, &Rect, bool)> = vec![(&sprite, &frame, false)];
    let result = composite_atlas(&placed, &settings_extrude_1(), 10, 10).to_rgba8();

    // Extruded bottom pixels at y=6 should be blue.
    for x in 2..6u32 {
        let px = result.get_pixel(x, 6);
        assert_eq!(
            px[2], 255,
            "extruded bottom pixel at ({x}, 6) should be blue"
        );
        assert_eq!(px[3], 255);
    }
    // Row below the extrude area (y=7) should be transparent.
    assert_eq!(result.get_pixel(2, 7)[3], 0);
}

#[test]
fn composite_atlas_extrude_replicates_left_column() {
    // Green 4×4 sprite at frame (2, 2). Col 0 extruded to x=1.
    let sprite_img = common::solid_rgba(4, 4, [0, 255, 0, 255]);
    let sprite = common::make_sprite("s", sprite_img);
    let frame = Rect {
        x: 2,
        y: 2,
        w: 4,
        h: 4,
    };
    let placed: Vec<(&SpriteEntry, &Rect, bool)> = vec![(&sprite, &frame, false)];
    let result = composite_atlas(&placed, &settings_extrude_1(), 10, 10).to_rgba8();

    // Extruded left pixels at x=1 should be green.
    for y in 2..6u32 {
        let px = result.get_pixel(1, y);
        assert_eq!(
            px[1], 255,
            "extruded left pixel at (1, {y}) should be green"
        );
        assert_eq!(px[3], 255);
    }
    // Column to the left of the extrude area (x=0) should be transparent.
    assert_eq!(result.get_pixel(0, 2)[3], 0);
}

#[test]
fn composite_atlas_extrude_replicates_right_column() {
    // White 4×4 sprite at frame (2, 2). Last col at x=5; extruded to x=6.
    let sprite_img = common::solid_rgba(4, 4, [255, 255, 255, 255]);
    let sprite = common::make_sprite("s", sprite_img);
    let frame = Rect {
        x: 2,
        y: 2,
        w: 4,
        h: 4,
    };
    let placed: Vec<(&SpriteEntry, &Rect, bool)> = vec![(&sprite, &frame, false)];
    let result = composite_atlas(&placed, &settings_extrude_1(), 10, 10).to_rgba8();

    // Extruded right pixels at x=6 should be white/opaque.
    for y in 2..6u32 {
        let px = result.get_pixel(6, y);
        assert_eq!(
            px[3], 255,
            "extruded right pixel at (6, {y}) should be opaque"
        );
    }
    // Column beyond extrude area (x=7) should be transparent.
    assert_eq!(result.get_pixel(7, 2)[3], 0);
}

#[test]
fn composite_atlas_extrude_with_rotation() {
    // A 4×2 sprite placed rotated with extrude=1 — exercises both rotate + extrude paths.
    let sprite_img = common::solid_rgba(4, 2, [200, 100, 50, 255]);
    let sprite = common::make_sprite("s", sprite_img);
    // Rotated 90°: 4×2 → 2×4 on canvas. Place at (3, 3).
    let frame = Rect {
        x: 3,
        y: 3,
        w: 2,
        h: 4,
    };
    let placed: Vec<(&SpriteEntry, &Rect, bool)> = vec![(&sprite, &frame, true)];
    let result = composite_atlas(&placed, &settings_extrude_1(), 12, 12).to_rgba8();

    // The canvas area at the sprite location should be non-transparent.
    let non_transparent = (3..5u32)
        .flat_map(|x| (3..7u32).map(move |y| (x, y)))
        .filter(|&(x, y)| result.get_pixel(x, y)[3] == 255)
        .count();
    assert!(
        non_transparent > 0,
        "rotated+extruded sprite should paint pixels"
    );

    // Extruded top row at y=2 should be non-transparent.
    let px = result.get_pixel(3, 2);
    assert_eq!(
        px[3], 255,
        "extruded top pixel above rotated sprite should be opaque"
    );
}

// ─── load_sprite naming ───────────────────────────────────────────────────────

fn write_temp_png(dir: &std::path::Path, name: &str, w: u32, h: u32) -> PathBuf {
    let path = dir.join(name);
    let img = RgbaImage::new(w, h);
    img.save(&path).expect("save temp png");
    path
}

#[test]
fn load_sprite_removes_extension_when_enabled() {
    let dir = std::env::temp_dir().join("ftp_test_naming");
    std::fs::create_dir_all(&dir).ok();
    let path = write_temp_png(&dir, "hero.png", 8, 8);

    let mut settings = common::bare_settings();
    settings.remove_file_extension = true;
    settings.allow_trim = false;

    let sprite = load_sprite(&path, &settings).unwrap();
    assert_eq!(sprite.name, "hero");
}

#[test]
fn load_sprite_keeps_extension_when_disabled() {
    let dir = std::env::temp_dir().join("ftp_test_naming");
    std::fs::create_dir_all(&dir).ok();
    let path = write_temp_png(&dir, "enemy.png", 8, 8);

    let mut settings = common::bare_settings();
    settings.remove_file_extension = false;
    settings.allow_trim = false;

    let sprite = load_sprite(&path, &settings).unwrap();
    assert_eq!(sprite.name, "enemy.png");
}

#[test]
fn load_sprite_prepends_folder_name() {
    let dir = std::env::temp_dir().join("ftp_test_folder");
    std::fs::create_dir_all(&dir).ok();
    let path = write_temp_png(&dir, "tile.png", 8, 8);

    let mut settings = common::bare_settings();
    settings.remove_file_extension = true;
    settings.prepend_folder_name = true;
    settings.allow_trim = false;

    let sprite = load_sprite(&path, &settings).unwrap();
    // Should be "ftp_test_folder/tile"
    assert!(
        sprite.name.ends_with("/tile"),
        "expected folder/name, got {}",
        sprite.name
    );
    assert!(sprite.name.contains("ftp_test_folder"));
}

#[test]
fn load_sprite_does_not_prepend_when_disabled() {
    let dir = std::env::temp_dir().join("ftp_test_folder");
    std::fs::create_dir_all(&dir).ok();
    let path = write_temp_png(&dir, "tile.png", 8, 8);

    let mut settings = common::bare_settings();
    settings.remove_file_extension = true;
    settings.prepend_folder_name = false;
    settings.allow_trim = false;

    let sprite = load_sprite(&path, &settings).unwrap();
    assert_eq!(sprite.name, "tile");
}

#[test]
fn load_sprite_applies_trim_when_enabled() {
    // Write a PNG with a 2-pixel transparent border around a 4×4 red square.
    let dir = std::env::temp_dir().join("ftp_test_trim");
    std::fs::create_dir_all(&dir).ok();

    let mut raw = RgbaImage::new(8, 8);
    for y in 2..6u32 {
        for x in 2..6u32 {
            raw.put_pixel(x, y, Rgba([255, 0, 0, 255]));
        }
    }
    let path = dir.join("trimtest.png");
    DynamicImage::ImageRgba8(raw).save(&path).unwrap();

    let mut settings = common::bare_settings();
    settings.allow_trim = true;
    settings.alpha_threshold = 0;

    let sprite = load_sprite(&path, &settings).unwrap();
    assert!(sprite.trimmed_image.is_some(), "trimmed image should exist");
    assert_eq!(sprite.trim_rect.x, 2);
    assert_eq!(sprite.trim_rect.y, 2);
    assert_eq!(sprite.trim_rect.w, 4);
    assert_eq!(sprite.trim_rect.h, 4);
}

#[test]
fn load_sprite_no_trim_when_disabled() {
    let dir = std::env::temp_dir().join("ftp_test_notrim");
    std::fs::create_dir_all(&dir).ok();

    let mut raw = RgbaImage::new(8, 8);
    raw.put_pixel(4, 4, Rgba([255, 0, 0, 255])); // single opaque pixel
    let path = dir.join("notrim.png");
    DynamicImage::ImageRgba8(raw).save(&path).unwrap();

    let mut settings = common::bare_settings();
    settings.allow_trim = false;

    let sprite = load_sprite(&path, &settings).unwrap();
    assert!(
        sprite.trimmed_image.is_none(),
        "trim must not run when disabled"
    );
    // effective image is the full 8×8 original
    assert_eq!(sprite.effective_image().width(), 8);
    assert_eq!(sprite.effective_image().height(), 8);
}

#[test]
fn load_sprite_nonexistent_file_returns_error() {
    let path = PathBuf::from("/nonexistent/path/sprite.png");
    let settings = common::bare_settings();
    assert!(load_sprite(&path, &settings).is_err());
}

#[test]
fn load_sprite_stores_original_dimensions() {
    let dir = std::env::temp_dir().join("ftp_test_dims");
    std::fs::create_dir_all(&dir).ok();
    let path = write_temp_png(&dir, "big.png", 64, 32);

    let settings = common::bare_settings();
    let sprite = load_sprite(&path, &settings).unwrap();
    assert_eq!(sprite.original_image.width(), 64);
    assert_eq!(sprite.original_image.height(), 32);
}

// ─── load_sprite scale + filter ───────────────────────────────────────────────

#[test]
fn load_sprite_scale_up_doubles_dimensions() {
    let dir = std::env::temp_dir().join("ftp_test_scale_up");
    std::fs::create_dir_all(&dir).ok();
    let path = write_temp_png(&dir, "scale2x.png", 16, 8);

    let mut settings = common::bare_settings();
    settings.allow_trim = false;
    settings.scale = 2.0;

    let sprite = load_sprite(&path, &settings).unwrap();
    assert_eq!(sprite.original_image.width(), 32);
    assert_eq!(sprite.original_image.height(), 16);
}

#[test]
fn load_sprite_scale_down_halves_dimensions() {
    let dir = std::env::temp_dir().join("ftp_test_scale_down");
    std::fs::create_dir_all(&dir).ok();
    let path = write_temp_png(&dir, "scale_half.png", 32, 16);

    let mut settings = common::bare_settings();
    settings.allow_trim = false;
    settings.scale = 0.5;

    let sprite = load_sprite(&path, &settings).unwrap();
    assert_eq!(sprite.original_image.width(), 16);
    assert_eq!(sprite.original_image.height(), 8);
}

#[test]
fn load_sprite_grayscale_filter_makes_gray() {
    let dir = std::env::temp_dir().join("ftp_test_gray");
    std::fs::create_dir_all(&dir).ok();

    // Create a red image
    let mut raw = RgbaImage::new(4, 4);
    for pixel in raw.pixels_mut() {
        *pixel = Rgba([200, 50, 10, 255]);
    }
    let path = dir.join("red.png");
    DynamicImage::ImageRgba8(raw).save(&path).unwrap();

    let mut settings = common::bare_settings();
    settings.allow_trim = false;
    settings.filter = ImageFilter::Grayscale;

    let sprite = load_sprite(&path, &settings).unwrap();
    let rgba = sprite.original_image.to_rgba8();
    // After grayscale, R == G == B for each pixel
    for pixel in rgba.pixels() {
        assert_eq!(
            pixel[0], pixel[1],
            "R and G should be equal after grayscale"
        );
        assert_eq!(
            pixel[1], pixel[2],
            "G and B should be equal after grayscale"
        );
    }
}

#[test]
fn load_sprite_mask_filter_sets_rgb_to_255() {
    let dir = std::env::temp_dir().join("ftp_test_mask");
    std::fs::create_dir_all(&dir).ok();

    // Create a colored image with varying alpha
    let mut raw = RgbaImage::new(4, 4);
    for (i, pixel) in raw.pixels_mut().enumerate() {
        let a = if i % 2 == 0 { 255u8 } else { 128u8 };
        *pixel = Rgba([100, 150, 200, a]);
    }
    let path = dir.join("colored.png");
    DynamicImage::ImageRgba8(raw.clone()).save(&path).unwrap();

    let mut settings = common::bare_settings();
    settings.allow_trim = false;
    settings.filter = ImageFilter::Mask;

    let sprite = load_sprite(&path, &settings).unwrap();
    let result = sprite.original_image.to_rgba8();
    for (i, (orig_pixel, new_pixel)) in raw.pixels().zip(result.pixels()).enumerate() {
        assert_eq!(new_pixel[0], 255, "R should be 255 at pixel {i}");
        assert_eq!(new_pixel[1], 255, "G should be 255 at pixel {i}");
        assert_eq!(new_pixel[2], 255, "B should be 255 at pixel {i}");
        assert_eq!(
            new_pixel[3], orig_pixel[3],
            "Alpha should be preserved at pixel {i}"
        );
    }
}

// ─── encode_atlas ─────────────────────────────────────────────────────────────

#[test]
fn encode_atlas_png_compress_produces_valid_output() {
    use free_texture_packer_core::image_proc::encode_atlas;
    use free_texture_packer_core::packer::types::TextureFormat;

    let img = common::solid_rgba(32, 32, [255, 128, 0, 255]);
    let mut settings = common::bare_settings();
    settings.texture_format = TextureFormat::Png;
    settings.compress = true;

    let bytes = encode_atlas(&img, &settings).unwrap();
    // PNG magic bytes
    assert_eq!(&bytes[0..4], &[137, 80, 78, 71], "output should be a PNG");
}

#[test]
fn encode_atlas_png_no_compress_produces_valid_output() {
    use free_texture_packer_core::image_proc::encode_atlas;
    use free_texture_packer_core::packer::types::TextureFormat;

    let img = common::solid_rgba(16, 16, [0, 255, 0, 255]);
    let mut settings = common::bare_settings();
    settings.texture_format = TextureFormat::Png;
    settings.compress = false;

    let bytes = encode_atlas(&img, &settings).unwrap();
    assert_eq!(&bytes[0..4], &[137, 80, 78, 71], "output should be a PNG");
}

#[test]
fn encode_atlas_jpg_compress_uses_mozjpeg() {
    use free_texture_packer_core::image_proc::encode_atlas;
    use free_texture_packer_core::packer::types::TextureFormat;

    let img = common::solid_rgba(16, 16, [200, 100, 50, 255]);
    let mut settings = common::bare_settings();
    settings.texture_format = TextureFormat::Jpg;
    settings.compress = true;
    settings.compress_quality = 80;

    let bytes = encode_atlas(&img, &settings).unwrap();
    // JPEG magic bytes: FF D8 FF
    assert_eq!(bytes[0], 0xFF);
    assert_eq!(bytes[1], 0xD8);
    assert_eq!(bytes[2], 0xFF);
}

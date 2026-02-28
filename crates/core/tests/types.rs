use free_texture_packer_core::packer::types::{
    ExportFormat, ImageFilter, MaxRectsMethod, PackerSettings, ScaleMethod, TextureFormat, TrimMode,
};

// ─── MaxRectsMethod Display ───────────────────────────────────────────────────

#[test]
fn max_rects_method_display_best_short_side_fit() {
    assert_eq!(
        MaxRectsMethod::BestShortSideFit.to_string(),
        "Best Short Side Fit"
    );
}

#[test]
fn max_rects_method_display_best_long_side_fit() {
    assert_eq!(
        MaxRectsMethod::BestLongSideFit.to_string(),
        "Best Long Side Fit"
    );
}

#[test]
fn max_rects_method_display_best_area_fit() {
    assert_eq!(MaxRectsMethod::BestAreaFit.to_string(), "Best Area Fit");
}

#[test]
fn max_rects_method_display_bottom_left_rule() {
    assert_eq!(
        MaxRectsMethod::BottomLeftRule.to_string(),
        "Bottom Left Rule"
    );
}

#[test]
fn max_rects_method_display_contact_point_rule() {
    assert_eq!(
        MaxRectsMethod::ContactPointRule.to_string(),
        "Contact Point Rule"
    );
}

// ─── TrimMode Display ─────────────────────────────────────────────────────────

#[test]
fn trim_mode_display_trim() {
    assert_eq!(TrimMode::Trim.to_string(), "Trim");
}

#[test]
fn trim_mode_display_crop() {
    assert_eq!(TrimMode::Crop.to_string(), "Crop");
}

// ─── ExportFormat Display ─────────────────────────────────────────────────────

#[test]
fn export_format_display_json_hash() {
    assert_eq!(ExportFormat::JsonHash.to_string(), "JSON Hash");
}

#[test]
fn export_format_display_json_array() {
    assert_eq!(ExportFormat::JsonArray.to_string(), "JSON Array");
}

#[test]
fn export_format_display_xml() {
    assert_eq!(ExportFormat::Xml.to_string(), "XML");
}

#[test]
fn export_format_display_phaser3() {
    assert_eq!(ExportFormat::Phaser3.to_string(), "Phaser 3");
}

#[test]
fn export_format_display_godot() {
    assert_eq!(ExportFormat::Godot.to_string(), "Godot");
}

#[test]
fn export_format_display_cocos2d() {
    assert_eq!(ExportFormat::Cocos2d.to_string(), "Cocos2d");
}

#[test]
fn export_format_display_css() {
    assert_eq!(ExportFormat::Css.to_string(), "CSS");
}

#[test]
fn export_format_display_pixi() {
    assert_eq!(ExportFormat::Pixi.to_string(), "Pixi");
}

// ─── TextureFormat Display + extension ────────────────────────────────────────

#[test]
fn texture_format_display_png() {
    assert_eq!(TextureFormat::Png.to_string(), "PNG");
}

#[test]
fn texture_format_display_jpg() {
    assert_eq!(TextureFormat::Jpg.to_string(), "JPG");
}

#[test]
fn texture_format_extension_png() {
    assert_eq!(TextureFormat::Png.extension(), "png");
}

#[test]
fn texture_format_extension_jpg() {
    assert_eq!(TextureFormat::Jpg.extension(), "jpg");
}

// ─── ScaleMethod Display ──────────────────────────────────────────────────────

#[test]
fn scale_method_display_nearest_neighbor() {
    assert_eq!(ScaleMethod::NearestNeighbor.to_string(), "Nearest Neighbor");
}

#[test]
fn scale_method_display_bilinear() {
    assert_eq!(ScaleMethod::Bilinear.to_string(), "Bilinear");
}

#[test]
fn scale_method_display_hermite() {
    assert_eq!(ScaleMethod::Hermite.to_string(), "Hermite");
}

#[test]
fn scale_method_display_bezier() {
    assert_eq!(ScaleMethod::Bezier.to_string(), "Bezier");
}

// ─── ImageFilter Display ──────────────────────────────────────────────────────

#[test]
fn image_filter_display_none() {
    assert_eq!(ImageFilter::None.to_string(), "None");
}

#[test]
fn image_filter_display_grayscale() {
    assert_eq!(ImageFilter::Grayscale.to_string(), "Grayscale");
}

#[test]
fn image_filter_display_mask() {
    assert_eq!(ImageFilter::Mask.to_string(), "Mask");
}

// ─── PackerSettings Default ───────────────────────────────────────────────────

#[test]
fn packer_settings_default_output_name() {
    assert_eq!(PackerSettings::default().output_name, "atlas");
}

#[test]
fn packer_settings_default_scale_is_one() {
    assert!((PackerSettings::default().scale - 1.0).abs() < f32::EPSILON);
}

#[test]
fn packer_settings_default_scale_method_is_nearest() {
    assert_eq!(
        PackerSettings::default().scale_method,
        ScaleMethod::NearestNeighbor
    );
}

#[test]
fn packer_settings_default_filter_is_none() {
    assert_eq!(PackerSettings::default().filter, ImageFilter::None);
}

#[test]
fn packer_settings_default_compress_is_false() {
    assert!(!PackerSettings::default().compress);
}

#[test]
fn packer_settings_default_compress_quality_is_80() {
    assert_eq!(PackerSettings::default().compress_quality, 80);
}

use image::DynamicImage;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Default maximum atlas dimension (width or height) in pixels.
pub const DEFAULT_MAX_ATLAS_SIZE: u32 = 4096;

/// Default pixel padding around each sprite in the atlas.
pub const DEFAULT_PADDING: u32 = 2;

/// Default alpha threshold below which a pixel is treated as transparent during trimming.
pub const DEFAULT_ALPHA_THRESHOLD: u8 = 0;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Size {
    pub w: u32,
    pub h: u32,
}

#[derive(Clone, Debug)]
pub struct SpriteEntry {
    pub path: PathBuf,
    pub name: String,
    pub original_image: DynamicImage,
    pub trimmed_image: Option<DynamicImage>,
    pub trim_rect: Rect,
}

impl SpriteEntry {
    pub fn effective_image(&self) -> &DynamicImage {
        self.trimmed_image.as_ref().unwrap_or(&self.original_image)
    }

    pub fn original_size(&self) -> Size {
        Size {
            w: self.original_image.width(),
            h: self.original_image.height(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PackedSprite {
    pub name: String,
    pub frame: Rect,
    pub source_size: Size,
    pub sprite_source_size: Rect,
    pub rotated: bool,
    pub trimmed: bool,
    pub duplicate_of: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct Atlas {
    pub image: DynamicImage,
    pub sprites: Vec<PackedSprite>,
    pub page: usize,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum MaxRectsMethod {
    BestShortSideFit,
    BestLongSideFit,
    BestAreaFit,
    BottomLeftRule,
    ContactPointRule,
}

impl std::fmt::Display for MaxRectsMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MaxRectsMethod::BestShortSideFit => write!(f, "Best Short Side Fit"),
            MaxRectsMethod::BestLongSideFit => write!(f, "Best Long Side Fit"),
            MaxRectsMethod::BestAreaFit => write!(f, "Best Area Fit"),
            MaxRectsMethod::BottomLeftRule => write!(f, "Bottom Left Rule"),
            MaxRectsMethod::ContactPointRule => write!(f, "Contact Point Rule"),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum TrimMode {
    Trim,
    Crop,
}

impl std::fmt::Display for TrimMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TrimMode::Trim => write!(f, "Trim"),
            TrimMode::Crop => write!(f, "Crop"),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum ExportFormat {
    JsonHash,
    JsonArray,
    Xml,
    Phaser3,
    Godot,
    Cocos2d,
    Css,
    Pixi,
}

impl std::fmt::Display for ExportFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExportFormat::JsonHash => write!(f, "JSON Hash"),
            ExportFormat::JsonArray => write!(f, "JSON Array"),
            ExportFormat::Xml => write!(f, "XML"),
            ExportFormat::Phaser3 => write!(f, "Phaser 3"),
            ExportFormat::Godot => write!(f, "Godot"),
            ExportFormat::Cocos2d => write!(f, "Cocos2d"),
            ExportFormat::Css => write!(f, "CSS"),
            ExportFormat::Pixi => write!(f, "Pixi"),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum TextureFormat {
    Png,
    Jpg,
}

impl std::fmt::Display for TextureFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TextureFormat::Png => write!(f, "PNG"),
            TextureFormat::Jpg => write!(f, "JPG"),
        }
    }
}

impl TextureFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            TextureFormat::Png => "png",
            TextureFormat::Jpg => "jpg",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum ScaleMethod {
    NearestNeighbor,
    Bilinear,
    Hermite,
    Bezier,
}

impl std::fmt::Display for ScaleMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScaleMethod::NearestNeighbor => write!(f, "Nearest Neighbor"),
            ScaleMethod::Bilinear => write!(f, "Bilinear"),
            ScaleMethod::Hermite => write!(f, "Hermite"),
            ScaleMethod::Bezier => write!(f, "Bezier"),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum ImageFilter {
    None,
    Grayscale,
    Mask,
}

impl std::fmt::Display for ImageFilter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ImageFilter::None => write!(f, "None"),
            ImageFilter::Grayscale => write!(f, "Grayscale"),
            ImageFilter::Mask => write!(f, "Mask"),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackerSettings {
    pub output_name: String,
    pub output_dir: String,
    pub max_width: u32,
    pub max_height: u32,
    pub fixed_size: bool,
    pub power_of_two: bool,
    pub allow_rotation: bool,
    pub padding: u32,
    pub extrude: u32,
    pub allow_trim: bool,
    pub trim_mode: TrimMode,
    pub alpha_threshold: u8,
    pub detect_identical: bool,
    pub remove_file_extension: bool,
    pub prepend_folder_name: bool,
    pub method: MaxRectsMethod,
    pub export_format: ExportFormat,
    pub texture_format: TextureFormat,
    pub scale: f32,
    pub scale_method: ScaleMethod,
    pub filter: ImageFilter,
    pub compress: bool,
    pub compress_quality: u8,
}

impl Default for PackerSettings {
    fn default() -> Self {
        Self {
            output_name: "atlas".to_string(),
            output_dir: ".".to_string(),
            max_width: DEFAULT_MAX_ATLAS_SIZE,
            max_height: DEFAULT_MAX_ATLAS_SIZE,
            fixed_size: false,
            power_of_two: true,
            allow_rotation: false,
            padding: DEFAULT_PADDING,
            extrude: 0,
            allow_trim: true,
            trim_mode: TrimMode::Trim,
            alpha_threshold: DEFAULT_ALPHA_THRESHOLD,
            detect_identical: true,
            remove_file_extension: true,
            prepend_folder_name: false,
            method: MaxRectsMethod::BestShortSideFit,
            export_format: ExportFormat::JsonHash,
            texture_format: TextureFormat::Png,
            scale: 1.0,
            scale_method: ScaleMethod::NearestNeighbor,
            filter: ImageFilter::None,
            compress: false,
            compress_quality: 80,
        }
    }
}

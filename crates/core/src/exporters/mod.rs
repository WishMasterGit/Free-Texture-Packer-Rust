pub mod cocos2d;
pub mod css;
pub mod godot;
pub mod json_array;
pub mod json_hash;
pub mod phaser3;
pub mod pixi;
pub mod xml;

pub const APP_NAME: &str = "Free Texture Packer (Rust)";
pub const VERSION: &str = "1.0";
pub const FORMAT: &str = "RGBA8888";

use crate::packer::types::{Atlas, ExportFormat, PackerSettings};
use anyhow::Result;

pub trait Exporter {
    fn export(&self, atlases: &[Atlas], settings: &PackerSettings)
        -> Result<Vec<(String, String)>>;
}

pub fn dispatch(
    format: &ExportFormat,
    atlases: &[Atlas],
    settings: &PackerSettings,
) -> Result<Vec<(String, String)>> {
    match format {
        ExportFormat::JsonHash => json_hash::JsonHashExporter.export(atlases, settings),
        ExportFormat::JsonArray => json_array::JsonArrayExporter.export(atlases, settings),
        ExportFormat::Xml => xml::XmlExporter.export(atlases, settings),
        ExportFormat::Phaser3 => phaser3::Phaser3Exporter.export(atlases, settings),
        ExportFormat::Godot => godot::GodotExporter.export(atlases, settings),
        ExportFormat::Cocos2d => cocos2d::Cocos2dExporter.export(atlases, settings),
        ExportFormat::Css => css::CssExporter.export(atlases, settings),
        ExportFormat::Pixi => pixi::PixiExporter.export(atlases, settings),
    }
}

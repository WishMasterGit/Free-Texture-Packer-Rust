use anyhow::Result;
use serde::Serialize;
use tera::{Context, Tera};

use crate::exporters::Exporter;
use crate::packer::types::{Atlas, PackerSettings};

const TEMPLATE: &str = include_str!("templates/xml.tera");

pub struct XmlExporter;

#[derive(Serialize)]
struct XmlContext {
    image_path: String,
    width: u32,
    height: u32,
    sprites: Vec<SubTextureContext>,
}

#[derive(Serialize)]
struct SubTextureContext {
    name: String,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    rotated: bool,
    trimmed: bool,
    frame_x: i32,
    frame_y: i32,
    frame_width: u32,
    frame_height: u32,
}

impl Exporter for XmlExporter {
    fn export(
        &self,
        atlases: &[Atlas],
        settings: &PackerSettings,
    ) -> Result<Vec<(String, String)>> {
        let mut files = Vec::new();

        for atlas in atlases {
            let suffix = if atlases.len() > 1 {
                format!("-{}", atlas.page)
            } else {
                String::new()
            };

            let image_name = format!(
                "{}{}.{}",
                settings.output_name,
                suffix,
                settings.texture_format.extension()
            );
            let data_name = format!("{}{}.xml", settings.output_name, suffix);

            let sprites: Vec<SubTextureContext> = atlas
                .sprites
                .iter()
                .map(|sprite| SubTextureContext {
                    name: sprite.name.clone(),
                    x: sprite.frame.x,
                    y: sprite.frame.y,
                    width: sprite.frame.w,
                    height: sprite.frame.h,
                    rotated: sprite.rotated,
                    trimmed: sprite.trimmed,
                    frame_x: sprite.sprite_source_size.x,
                    frame_y: sprite.sprite_source_size.y,
                    frame_width: sprite.source_size.w,
                    frame_height: sprite.source_size.h,
                })
                .collect();

            let ctx_data = XmlContext {
                image_path: image_name,
                width: atlas.width,
                height: atlas.height,
                sprites,
            };

            let context = Context::from_serialize(&ctx_data)?;
            let output = Tera::one_off(TEMPLATE, &context, true)?;
            files.push((data_name, output));
        }

        Ok(files)
    }
}

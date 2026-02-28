use std::collections::BTreeMap;

use anyhow::Result;
use serde::Serialize;
use tera::{Context, Tera};

use crate::exporters::Exporter;
use crate::exporters::{APP_NAME, FORMAT, VERSION};
use crate::packer::types::{Atlas, PackerSettings, Rect, Size};

const TEMPLATE: &str = include_str!("templates/json_hash.tera");

pub struct JsonHashExporter;

#[derive(Serialize)]
struct JsonHashContext {
    frames: BTreeMap<String, FrameEntry>,
    meta: MetaContext,
}

#[derive(Serialize)]
struct FrameEntry {
    frame: Rect,
    rotated: bool,
    trimmed: bool,
    sprite_source_size: Rect,
    source_size: Size,
}

#[derive(Serialize)]
struct MetaContext {
    app: &'static str,
    version: &'static str,
    image: String,
    format: &'static str,
    size: Size,
    scale: &'static str,
}

impl Exporter for JsonHashExporter {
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
            let data_name = format!("{}{}.json", settings.output_name, suffix);

            let frames: BTreeMap<String, FrameEntry> = atlas
                .sprites
                .iter()
                .map(|sprite| {
                    (
                        sprite.name.clone(),
                        FrameEntry {
                            frame: sprite.frame.clone(),
                            rotated: sprite.rotated,
                            trimmed: sprite.trimmed,
                            sprite_source_size: sprite.sprite_source_size.clone(),
                            source_size: sprite.source_size.clone(),
                        },
                    )
                })
                .collect();

            let ctx_data = JsonHashContext {
                frames,
                meta: MetaContext {
                    app: APP_NAME,
                    version: VERSION,
                    image: image_name,
                    format: FORMAT,
                    size: Size {
                        w: atlas.width,
                        h: atlas.height,
                    },
                    scale: "1",
                },
            };

            let context = Context::from_serialize(&ctx_data)?;
            let output = Tera::one_off(TEMPLATE, &context, false)?;
            files.push((data_name, output));
        }

        Ok(files)
    }
}

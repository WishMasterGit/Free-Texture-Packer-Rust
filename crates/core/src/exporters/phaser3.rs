use anyhow::Result;
use serde::Serialize;
use tera::{Context, Tera};

use crate::exporters::Exporter;
use crate::exporters::{APP_NAME, FORMAT, VERSION};
use crate::packer::types::{Atlas, PackerSettings, Rect, Size};

const TEMPLATE: &str = include_str!("templates/phaser3.tera");

pub struct Phaser3Exporter;

#[derive(Serialize)]
struct Phaser3Context {
    textures: Vec<Phaser3Texture>,
    app: &'static str,
    version: &'static str,
}

#[derive(Serialize)]
struct Phaser3Texture {
    image: String,
    format: &'static str,
    size: Size,
    scale: u32,
    frames: Vec<Phaser3Frame>,
}

#[derive(Serialize)]
struct Phaser3Frame {
    filename: String,
    rotated: bool,
    trimmed: bool,
    source_size: Size,
    sprite_source_size: Rect,
    frame: Rect,
}

impl Exporter for Phaser3Exporter {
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

            let frames: Vec<Phaser3Frame> = atlas
                .sprites
                .iter()
                .map(|sprite| Phaser3Frame {
                    filename: sprite.name.clone(),
                    rotated: sprite.rotated,
                    trimmed: sprite.trimmed,
                    source_size: sprite.source_size.clone(),
                    sprite_source_size: sprite.sprite_source_size.clone(),
                    frame: sprite.frame.clone(),
                })
                .collect();

            let ctx_data = Phaser3Context {
                textures: vec![Phaser3Texture {
                    image: image_name,
                    format: FORMAT,
                    size: Size {
                        w: atlas.width,
                        h: atlas.height,
                    },
                    scale: 1,
                    frames,
                }],
                app: APP_NAME,
                version: VERSION,
            };

            let context = Context::from_serialize(&ctx_data)?;
            let output = Tera::one_off(TEMPLATE, &context, false)?;
            files.push((data_name, output));
        }

        Ok(files)
    }
}

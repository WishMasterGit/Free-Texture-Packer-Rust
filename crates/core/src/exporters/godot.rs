use anyhow::Result;
use serde::Serialize;
use tera::{Context, Tera};

use crate::exporters::Exporter;
use crate::packer::types::{Atlas, PackerSettings};

const TEMPLATE: &str = include_str!("templates/godot.tera");

pub struct GodotExporter;

#[derive(Serialize)]
struct GodotContext {
    image_name: String,
    load_steps: usize,
    sub_resources: Vec<GodotSubResource>,
}

#[derive(Serialize)]
struct GodotSubResource {
    id: usize,
    region_x: i32,
    region_y: i32,
    region_w: u32,
    region_h: u32,
    trimmed: bool,
    margin_x: i32,
    margin_y: i32,
    margin_w: i32,
    margin_h: i32,
}

impl Exporter for GodotExporter {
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
            let data_name = format!("{}{}.tres", settings.output_name, suffix);

            let sub_resources: Vec<GodotSubResource> = atlas
                .sprites
                .iter()
                .enumerate()
                .map(|(idx, sprite)| GodotSubResource {
                    id: idx + 2,
                    region_x: sprite.frame.x,
                    region_y: sprite.frame.y,
                    region_w: sprite.frame.w,
                    region_h: sprite.frame.h,
                    trimmed: sprite.trimmed,
                    margin_x: sprite.sprite_source_size.x,
                    margin_y: sprite.sprite_source_size.y,
                    margin_w: sprite.source_size.w as i32 - sprite.sprite_source_size.w as i32,
                    margin_h: sprite.source_size.h as i32 - sprite.sprite_source_size.h as i32,
                })
                .collect();

            let ctx_data = GodotContext {
                image_name,
                load_steps: atlas.sprites.len() + 1,
                sub_resources,
            };

            let context = Context::from_serialize(&ctx_data)?;
            let output = Tera::one_off(TEMPLATE, &context, false)?;
            files.push((data_name, output));
        }

        Ok(files)
    }
}

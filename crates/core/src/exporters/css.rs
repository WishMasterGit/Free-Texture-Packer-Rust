use anyhow::Result;
use serde::Serialize;
use tera::{Context, Tera};

use crate::exporters::Exporter;
use crate::packer::types::{Atlas, PackerSettings};

const TEMPLATE: &str = include_str!("templates/css.tera");

pub struct CssExporter;

#[derive(Serialize)]
struct CssContext {
    image_name: String,
    sprites: Vec<CssSpriteContext>,
}

#[derive(Serialize)]
struct CssSpriteContext {
    safe_name: String,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

impl Exporter for CssExporter {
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
            let data_name = format!("{}{}.css", settings.output_name, suffix);

            let sprites: Vec<CssSpriteContext> = atlas
                .sprites
                .iter()
                .map(|sprite| {
                    let safe_name = sprite.name.replace(['.', '/', '\\', ' '], "-");
                    CssSpriteContext {
                        safe_name,
                        x: sprite.frame.x,
                        y: sprite.frame.y,
                        width: sprite.frame.w,
                        height: sprite.frame.h,
                    }
                })
                .collect();

            let ctx_data = CssContext {
                image_name,
                sprites,
            };

            let context = Context::from_serialize(&ctx_data)?;
            let output = Tera::one_off(TEMPLATE, &context, false)?;
            files.push((data_name, output));
        }

        Ok(files)
    }
}

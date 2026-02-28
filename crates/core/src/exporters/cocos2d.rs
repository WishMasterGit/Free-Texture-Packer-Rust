use anyhow::Result;
use serde::Serialize;
use tera::{Context, Tera};

use crate::exporters::Exporter;
use crate::packer::types::{Atlas, PackerSettings};

const TEMPLATE: &str = include_str!("templates/cocos2d.tera");

pub struct Cocos2dExporter;

#[derive(Serialize)]
struct Cocos2dContext {
    image_name: String,
    width: u32,
    height: u32,
    sprites: Vec<Cocos2dSpriteContext>,
}

#[derive(Serialize)]
struct Cocos2dSpriteContext {
    name: String,
    frame_x: i32,
    frame_y: i32,
    frame_w: u32,
    frame_h: u32,
    offset_x: i32,
    offset_y: i32,
    rotated: bool,
    scr_x: i32,
    scr_y: i32,
    scr_w: u32,
    scr_h: u32,
    source_w: u32,
    source_h: u32,
}

impl Exporter for Cocos2dExporter {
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
            let data_name = format!("{}{}.plist", settings.output_name, suffix);

            let sprites: Vec<Cocos2dSpriteContext> = atlas
                .sprites
                .iter()
                .map(|sprite| Cocos2dSpriteContext {
                    name: sprite.name.clone(),
                    frame_x: sprite.frame.x,
                    frame_y: sprite.frame.y,
                    frame_w: sprite.frame.w,
                    frame_h: sprite.frame.h,
                    offset_x: sprite.sprite_source_size.x,
                    offset_y: sprite.sprite_source_size.y,
                    rotated: sprite.rotated,
                    scr_x: sprite.sprite_source_size.x,
                    scr_y: sprite.sprite_source_size.y,
                    scr_w: sprite.sprite_source_size.w,
                    scr_h: sprite.sprite_source_size.h,
                    source_w: sprite.source_size.w,
                    source_h: sprite.source_size.h,
                })
                .collect();

            let ctx_data = Cocos2dContext {
                image_name,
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

use anyhow::{Context, Result};
use image::DynamicImage;
use std::io::Cursor;

use crate::packer::types::{PackerSettings, TextureFormat};

pub fn encode_atlas(img: &DynamicImage, settings: &PackerSettings) -> Result<Vec<u8>> {
    match settings.texture_format {
        TextureFormat::Png => encode_png(img, settings),
        TextureFormat::Jpg => encode_jpg(img, settings),
    }
}

fn encode_png(img: &DynamicImage, settings: &PackerSettings) -> Result<Vec<u8>> {
    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, image::ImageFormat::Png)
        .context("Failed to encode PNG")?;
    let bytes = buf.into_inner();

    if settings.compress {
        let opts = oxipng::Options::default();
        oxipng::optimize_from_memory(&bytes, &opts).context("oxipng optimization failed")
    } else {
        Ok(bytes)
    }
}

fn encode_jpg(img: &DynamicImage, settings: &PackerSettings) -> Result<Vec<u8>> {
    if settings.compress {
        let rgb = img.to_rgb8();
        let width = rgb.width() as usize;
        let height = rgb.height() as usize;

        let mut comp = mozjpeg::Compress::new(mozjpeg::ColorSpace::JCS_RGB);
        comp.set_size(width, height);
        comp.set_quality(settings.compress_quality as f32);
        let mut comp = comp
            .start_compress(Vec::new())
            .context("mozjpeg compress start failed")?;
        comp.write_scanlines(rgb.as_raw())
            .context("mozjpeg write_scanlines failed")?;
        comp.finish().context("mozjpeg finish failed")
    } else {
        let mut buf = Cursor::new(Vec::new());
        img.write_to(&mut buf, image::ImageFormat::Jpeg)
            .context("Failed to encode JPEG")?;
        Ok(buf.into_inner())
    }
}

use anyhow::{Context, Result};
use clap::Parser;
use serde::Deserialize;
use std::path::PathBuf;

use free_texture_packer_core::exporters;
use free_texture_packer_core::image_proc::{encode_atlas, load_sprite};
use free_texture_packer_core::packer;
use free_texture_packer_core::packer::types::{ExportFormat, PackerSettings};

/// .ftpp project file format (mirrors free-tex-packer-cli)
#[derive(Deserialize, Default)]
struct ProjectFile {
    #[serde(default)]
    images: Vec<PathBuf>,
    #[serde(default)]
    folders: Vec<PathBuf>,
    #[serde(rename = "packOptions", default)]
    pack_options: PackerSettings,
}

/// CLI arguments
#[derive(Parser)]
#[command(name = "free-texture-packer", about = "Texture atlas packer")]
struct Cli {
    /// .ftpp project file (conflicts with --input)
    #[arg(long, conflicts_with = "input")]
    project: Option<PathBuf>,

    /// Input image files or directories
    #[arg(long, num_args = 1..)]
    input: Vec<PathBuf>,

    /// Output directory (overrides project packOptions)
    #[arg(long, short)]
    output: Option<PathBuf>,

    /// Atlas base name (default: atlas)
    #[arg(long, default_value = "atlas")]
    name: String,

    /// Export format: json-hash | json-array | xml | phaser3 | css | pixi | godot | cocos2d
    #[arg(long, default_value = "json-hash")]
    format: String,

    /// Maximum atlas width
    #[arg(long)]
    max_width: Option<u32>,

    /// Maximum atlas height
    #[arg(long)]
    max_height: Option<u32>,

    /// Padding around each sprite in pixels
    #[arg(long)]
    padding: Option<u32>,

    /// Force power-of-two atlas dimensions
    #[arg(long)]
    power_of_two: Option<bool>,

    /// Allow sprite rotation
    #[arg(long)]
    allow_rotation: Option<bool>,

    /// Allow alpha trimming
    #[arg(long)]
    allow_trim: Option<bool>,
}

fn parse_format(s: &str) -> Result<ExportFormat> {
    match s {
        "json-hash" => Ok(ExportFormat::JsonHash),
        "json-array" => Ok(ExportFormat::JsonArray),
        "xml" => Ok(ExportFormat::Xml),
        "phaser3" => Ok(ExportFormat::Phaser3),
        "css" => Ok(ExportFormat::Css),
        "pixi" => Ok(ExportFormat::Pixi),
        "godot" => Ok(ExportFormat::Godot),
        "cocos2d" => Ok(ExportFormat::Cocos2d),
        other => anyhow::bail!("Unknown export format: {other}. Valid: json-hash, json-array, xml, phaser3, css, pixi, godot, cocos2d"),
    }
}

const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "bmp", "gif", "tiff", "webp"];

fn is_image(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| IMAGE_EXTENSIONS.contains(&e.to_lowercase().as_str()))
        .unwrap_or(false)
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // 1. Build project / settings
    let mut project = if let Some(ref project_path) = cli.project {
        let json = std::fs::read_to_string(project_path)
            .with_context(|| format!("Failed to read project file {:?}", project_path))?;
        serde_json::from_str::<ProjectFile>(&json)
            .with_context(|| format!("Failed to parse project file {:?}", project_path))?
    } else {
        let mut p = ProjectFile::default();
        p.images = cli.input.iter().filter(|p| p.is_file()).cloned().collect();
        p.folders = cli.input.iter().filter(|p| p.is_dir()).cloned().collect();
        p
    };

    // 2. Apply CLI overrides on top of pack_options
    let settings: &mut PackerSettings = &mut project.pack_options;
    settings.output_name = cli.name.clone();

    if let Some(ref out) = cli.output {
        settings.output_dir = out.to_string_lossy().to_string();
    }

    let export_format = parse_format(&cli.format)?;
    settings.export_format = export_format.clone();

    if let Some(v) = cli.max_width {
        settings.max_width = v;
    }
    if let Some(v) = cli.max_height {
        settings.max_height = v;
    }
    if let Some(v) = cli.padding {
        settings.padding = v;
    }
    if let Some(v) = cli.power_of_two {
        settings.power_of_two = v;
    }
    if let Some(v) = cli.allow_rotation {
        settings.allow_rotation = v;
    }
    if let Some(v) = cli.allow_trim {
        settings.allow_trim = v;
    }

    // 3. Collect SpriteEntry instances
    let mut sprite_entries = Vec::new();

    for path in &project.images {
        if is_image(path) {
            let sprite = load_sprite(path, settings)
                .with_context(|| format!("Failed to load image {:?}", path))?;
            sprite_entries.push(sprite);
        }
    }

    for folder in &project.folders {
        let entries = walkdir::WalkDir::new(folder)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .filter(|e| is_image(e.path()));

        for entry in entries {
            let sprite = load_sprite(entry.path(), settings)
                .with_context(|| format!("Failed to load image {:?}", entry.path()))?;
            sprite_entries.push(sprite);
        }
    }

    if sprite_entries.is_empty() {
        anyhow::bail!("No sprites to pack. Provide --input or --project with images.");
    }

    // 4. Pack
    let atlases = packer::pack(&sprite_entries, settings);

    // 5. Export data files
    let data_files = exporters::dispatch(&export_format, &atlases, settings)
        .context("Export dispatch failed")?;

    // 6. Write output files
    let output_dir = std::path::Path::new(&settings.output_dir);
    std::fs::create_dir_all(output_dir)
        .with_context(|| format!("Failed to create output directory {:?}", output_dir))?;

    for (filename, content) in &data_files {
        let path = output_dir.join(filename);
        std::fs::write(&path, content).with_context(|| format!("Failed to write {:?}", path))?;
    }

    // 7. Write atlas images
    for atlas in &atlases {
        let suffix = if atlases.len() > 1 {
            format!("-{}", atlas.page)
        } else {
            String::new()
        };
        let img_name = format!(
            "{}{}.{}",
            settings.output_name,
            suffix,
            settings.texture_format.extension()
        );
        let img_path = output_dir.join(&img_name);
        let bytes = encode_atlas(&atlas.image, settings)
            .with_context(|| format!("Failed to encode atlas image {img_name}"))?;
        std::fs::write(&img_path, &bytes)
            .with_context(|| format!("Failed to write atlas image {:?}", img_path))?;
    }

    // 8. Summary
    let total_sprites: usize = atlases.iter().map(|a| a.sprites.len()).sum();
    println!(
        "Packed {} sprites into {} atlas page(s) → {}",
        total_sprites,
        atlases.len(),
        settings.output_dir
    );

    Ok(())
}

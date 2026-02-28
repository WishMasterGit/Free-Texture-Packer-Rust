use egui::{TextureHandle, Vec2};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::ui::{file_list, preview, settings, toolbar};
use free_texture_packer_core::exporters;
use free_texture_packer_core::image_proc;
use free_texture_packer_core::image_proc::encode_atlas;
use free_texture_packer_core::packer;
use free_texture_packer_core::packer::types::{Atlas, PackedSprite, PackerSettings, SpriteEntry};

/// .ftpp project file format shared with the CLI.
#[derive(Serialize, Deserialize, Default)]
struct ProjectFile {
    #[serde(default)]
    images: Vec<PathBuf>,
    #[serde(default)]
    folders: Vec<PathBuf>,
    #[serde(rename = "packOptions", default)]
    pack_options: PackerSettings,
}

pub struct App {
    sprites: Vec<SpriteEntry>,
    atlases: Vec<Atlas>,
    atlas_textures: Vec<TextureHandle>,
    current_page: usize,
    zoom: f32,
    pan: Vec2,
    settings: PackerSettings,
    status: String,
    selected_sprite: Option<usize>,
}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            sprites: Vec::new(),
            atlases: Vec::new(),
            atlas_textures: Vec::new(),
            current_page: 0,
            zoom: 1.0,
            pan: Vec2::ZERO,
            settings: PackerSettings::default(),
            status: "Ready".to_string(),
            selected_sprite: None,
        }
    }

    fn add_files(&mut self) {
        if let Some(paths) = rfd::FileDialog::new()
            .add_filter(
                "Images",
                &["png", "jpg", "jpeg", "bmp", "gif", "tiff", "webp"],
            )
            .pick_files()
        {
            self.load_paths(paths);
        }
    }

    fn add_folder(&mut self) {
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            let paths: Vec<PathBuf> = walkdir::WalkDir::new(folder)
                .into_iter()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_type().is_file())
                .filter(|e| {
                    let ext = e
                        .path()
                        .extension()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_lowercase();
                    matches!(
                        ext.as_str(),
                        "png" | "jpg" | "jpeg" | "bmp" | "gif" | "tiff" | "webp"
                    )
                })
                .map(|e| e.path().to_path_buf())
                .collect();
            self.load_paths(paths);
        }
    }

    fn load_paths(&mut self, paths: Vec<PathBuf>) {
        let mut loaded = 0;
        let mut errors = 0;
        for path in paths {
            // Skip duplicates
            if self.sprites.iter().any(|s| s.path == path) {
                continue;
            }
            match image_proc::load_sprite(&path, &self.settings) {
                Ok(sprite) => {
                    self.sprites.push(sprite);
                    loaded += 1;
                }
                Err(e) => {
                    eprintln!("Failed to load {:?}: {}", path, e);
                    errors += 1;
                }
            }
        }
        if errors == 0 {
            self.status = format!("Loaded {} file(s). {} total.", loaded, self.sprites.len());
        } else {
            self.status = format!(
                "Loaded {} file(s), {} error(s). {} total.",
                loaded,
                errors,
                self.sprites.len()
            );
        }
    }

    fn do_pack(&mut self, ctx: &egui::Context) {
        if self.sprites.is_empty() {
            self.status = "No sprites to pack.".to_string();
            return;
        }

        self.status = "Packing...".to_string();
        let atlases = packer::pack(&self.sprites, &self.settings);

        // Upload textures to GPU
        self.atlas_textures.clear();
        for (i, atlas) in atlases.iter().enumerate() {
            let rgba_img = atlas.image.to_rgba8();
            let color_image = egui::ColorImage::from_rgba_unmultiplied(
                [atlas.image.width() as usize, atlas.image.height() as usize],
                rgba_img.as_flat_samples().as_slice(),
            );
            let handle = ctx.load_texture(
                format!("atlas_{}", i),
                color_image,
                egui::TextureOptions::LINEAR,
            );
            self.atlas_textures.push(handle);
        }

        let total_sprites: usize = atlases.iter().map(|a| a.sprites.len()).sum();
        self.status = format!(
            "Packed {} sprites into {} page(s).",
            total_sprites,
            atlases.len()
        );
        self.atlases = atlases;
        self.current_page = 0;
    }

    fn do_export(&mut self) {
        if self.atlases.is_empty() {
            self.status = "Nothing to export. Pack first.".to_string();
            return;
        }

        let format = self.settings.export_format.clone();
        match exporters::dispatch(&format, &self.atlases, &self.settings) {
            Ok(data_files) => {
                let out_dir = std::path::Path::new(&self.settings.output_dir);

                // Save data files
                let mut written = 0;
                for (name, content) in &data_files {
                    let path = out_dir.join(name);
                    if let Err(e) = std::fs::write(&path, content) {
                        self.status = format!("Export error: {}", e);
                        return;
                    }
                    written += 1;
                }

                // Save atlas images using encode_atlas
                let mut page_info: Vec<String> = Vec::new();
                for atlas in &self.atlases {
                    let suffix = if self.atlases.len() > 1 {
                        format!("-{}", atlas.page)
                    } else {
                        String::new()
                    };
                    let img_name = format!(
                        "{}{}.{}",
                        self.settings.output_name,
                        suffix,
                        self.settings.texture_format.extension()
                    );
                    let img_path = out_dir.join(&img_name);
                    match encode_atlas(&atlas.image, &self.settings) {
                        Ok(bytes) => {
                            if let Err(e) = std::fs::write(&img_path, &bytes) {
                                self.status = format!("Image save error: {}", e);
                                return;
                            }
                            let kb = bytes.len() / 1024;
                            page_info.push(format!("{} ({} KB)", img_name, kb));
                            written += 1;
                        }
                        Err(e) => {
                            self.status = format!("Image encode error: {}", e);
                            return;
                        }
                    }
                }

                if page_info.is_empty() {
                    self.status = format!(
                        "Exported {} file(s) to {}",
                        written, self.settings.output_dir
                    );
                } else {
                    self.status = format!(
                        "Exported {} page(s): {}",
                        page_info.len(),
                        page_info.join(", ")
                    );
                }
            }
            Err(e) => {
                self.status = format!("Export error: {}", e);
            }
        }
    }

    fn open_project(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("FTP Project", &["ftpp"])
            .pick_file()
        {
            match std::fs::read_to_string(&path) {
                Ok(json) => match serde_json::from_str::<ProjectFile>(&json) {
                    Ok(project) => {
                        self.settings = project.pack_options;
                        let mut all_paths: Vec<PathBuf> = project.images;
                        for folder in project.folders {
                            let files: Vec<PathBuf> = walkdir::WalkDir::new(&folder)
                                .into_iter()
                                .filter_map(|e| e.ok())
                                .filter(|e| e.file_type().is_file())
                                .filter(|e| {
                                    let ext = e
                                        .path()
                                        .extension()
                                        .and_then(|s| s.to_str())
                                        .unwrap_or("")
                                        .to_lowercase();
                                    matches!(
                                        ext.as_str(),
                                        "png" | "jpg" | "jpeg" | "bmp" | "gif" | "tiff" | "webp"
                                    )
                                })
                                .map(|e| e.path().to_path_buf())
                                .collect();
                            all_paths.extend(files);
                        }
                        self.load_paths(all_paths);
                        self.status =
                            format!("Opened project {:?}", path.file_name().unwrap_or_default());
                    }
                    Err(e) => {
                        self.status = format!("Failed to parse project: {}", e);
                    }
                },
                Err(e) => {
                    self.status = format!("Failed to read project: {}", e);
                }
            }
        }
    }

    fn save_project(&self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("FTP Project", &["ftpp"])
            .save_file()
        {
            let image_paths: Vec<PathBuf> = self.sprites.iter().map(|s| s.path.clone()).collect();
            let project = ProjectFile {
                images: image_paths,
                folders: Vec::new(),
                pack_options: self.settings.clone(),
            };
            match serde_json::to_string_pretty(&project) {
                Ok(json) => {
                    if let Err(e) = std::fs::write(&path, json) {
                        eprintln!("Failed to save project: {}", e);
                    }
                }
                Err(e) => {
                    eprintln!("Failed to serialize project: {}", e);
                }
            }
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if dropped.is_empty() {
            return;
        }

        let paths: Vec<PathBuf> = dropped.into_iter().filter_map(|f| f.path).collect();

        // Expand folders
        let mut all_paths: Vec<PathBuf> = Vec::new();
        for path in paths {
            if path.is_dir() {
                let files: Vec<PathBuf> = walkdir::WalkDir::new(&path)
                    .into_iter()
                    .filter_map(|e| e.ok())
                    .filter(|e| e.file_type().is_file())
                    .filter(|e| {
                        let ext = e
                            .path()
                            .extension()
                            .and_then(|s| s.to_str())
                            .unwrap_or("")
                            .to_lowercase();
                        matches!(
                            ext.as_str(),
                            "png" | "jpg" | "jpeg" | "bmp" | "gif" | "tiff" | "webp"
                        )
                    })
                    .map(|e| e.path().to_path_buf())
                    .collect();
                all_paths.extend(files);
            } else {
                let ext = path
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                if matches!(
                    ext.as_str(),
                    "png" | "jpg" | "jpeg" | "bmp" | "gif" | "tiff" | "webp"
                ) {
                    all_paths.push(path);
                }
            }
        }

        self.load_paths(all_paths);
    }

    fn sprite_pages(&self) -> Vec<Vec<PackedSprite>> {
        self.atlases.iter().map(|a| a.sprites.clone()).collect()
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Handle drag & drop
        self.handle_dropped_files(ctx);

        // Top toolbar
        let has_atlases = !self.atlases.is_empty();
        let actions = egui::TopBottomPanel::top("toolbar")
            .show(ctx, |ui| toolbar::show(ui, &self.status, has_atlases))
            .inner;

        if actions.add_files {
            self.add_files();
        }
        if actions.add_folder {
            self.add_folder();
        }
        if actions.pack {
            self.do_pack(ctx);
        }
        if actions.export {
            self.do_export();
        }
        if actions.clear {
            self.sprites.clear();
            self.atlases.clear();
            self.atlas_textures.clear();
            self.selected_sprite = None;
            self.current_page = 0;
            self.status = "Cleared.".to_string();
        }
        if actions.open_project {
            self.open_project();
        }
        if actions.save_project {
            self.save_project();
        }

        // Left panel — file list
        let file_list_result = egui::SidePanel::left("file_list")
            .resizable(true)
            .default_width(200.0)
            .show(ctx, |ui| {
                ui.heading("Sprites");
                ui.separator();
                file_list::show(ui, &self.sprites, self.selected_sprite)
            })
            .inner;

        if let Some(idx) = file_list_result.remove_index {
            self.sprites.remove(idx);
            if self.selected_sprite == Some(idx) {
                self.selected_sprite = None;
            }
        }
        if let Some(idx) = file_list_result.selected_index {
            self.selected_sprite = Some(idx);
        }

        // Right panel — settings
        egui::SidePanel::right("settings_panel")
            .resizable(true)
            .default_width(220.0)
            .show(ctx, |ui| {
                ui.heading("Settings");
                ui.separator();
                settings::show(ui, &mut self.settings);
            });

        // Central panel — atlas preview
        let sprite_pages = self.sprite_pages();
        let preview_actions = egui::CentralPanel::default()
            .show(ctx, |ui| {
                preview::show(
                    ui,
                    &self.atlas_textures,
                    &sprite_pages,
                    &mut self.current_page,
                    &mut self.zoom,
                    &mut self.pan,
                    self.selected_sprite,
                )
            })
            .inner;

        if preview_actions.prev_page && self.current_page > 0 {
            self.current_page -= 1;
        }
        if preview_actions.next_page && self.current_page + 1 < self.atlas_textures.len() {
            self.current_page += 1;
        }
    }
}

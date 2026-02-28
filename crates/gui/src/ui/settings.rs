use egui::Ui;

use free_texture_packer_core::packer::types::{
    ExportFormat, ImageFilter, MaxRectsMethod, PackerSettings, ScaleMethod, TextureFormat, TrimMode,
};

/// Minimum allowed atlas dimension (width or height) in the settings UI.
const MIN_ATLAS_SIZE: u32 = 64;

/// Maximum allowed atlas dimension (width or height) in the settings UI.
const MAX_ATLAS_SIZE: u32 = 8192;

/// DragValue speed for atlas size sliders (logical pixels per drag-pixel).
const ATLAS_SIZE_DRAG_SPEED: f64 = 16.0;

/// Maximum padding value exposed in the UI.
const MAX_PADDING: u32 = 64;

/// Maximum extrude value exposed in the UI.
const MAX_EXTRUDE: u32 = 16;

/// Desired pixel width of the output-directory text field.
const OUTPUT_DIR_FIELD_WIDTH: f32 = 120.0;

/// Scale slider range minimum.
const MIN_SCALE: f32 = 0.1;

/// Scale slider range maximum.
const MAX_SCALE: f32 = 4.0;

/// Scale slider step size.
const SCALE_STEP: f64 = 0.05;

pub fn show(ui: &mut Ui, settings: &mut PackerSettings) {
    egui::ScrollArea::vertical()
        .id_salt("settings_scroll")
        .show(ui, |ui| {
            // Output section
            egui::CollapsingHeader::new("Output")
                .default_open(true)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Name:");
                        ui.text_edit_singleline(&mut settings.output_name);
                    });

                    ui.horizontal(|ui| {
                        ui.label("Directory:");
                        ui.add(
                            egui::TextEdit::singleline(&mut settings.output_dir)
                                .desired_width(OUTPUT_DIR_FIELD_WIDTH),
                        );
                        if ui.small_button("Browse").clicked() {
                            if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                settings.output_dir = path.to_string_lossy().to_string();
                            }
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.label("Format:");
                        egui::ComboBox::from_id_salt("tex_format")
                            .selected_text(settings.texture_format.to_string())
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut settings.texture_format,
                                    TextureFormat::Png,
                                    "PNG",
                                );
                                ui.selectable_value(
                                    &mut settings.texture_format,
                                    TextureFormat::Jpg,
                                    "JPG",
                                );
                            });
                    });

                    ui.checkbox(&mut settings.compress, "Compress output");

                    if settings.texture_format == TextureFormat::Jpg && settings.compress {
                        ui.horizontal(|ui| {
                            ui.label("JPEG quality:");
                            ui.add(
                                egui::Slider::new(&mut settings.compress_quality, 1u8..=100u8)
                                    .text("quality"),
                            );
                        });
                    }
                });

            // Dimensions section
            egui::CollapsingHeader::new("Dimensions")
                .default_open(true)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Max Width:");
                        ui.add(
                            egui::DragValue::new(&mut settings.max_width)
                                .range(MIN_ATLAS_SIZE..=MAX_ATLAS_SIZE)
                                .speed(ATLAS_SIZE_DRAG_SPEED),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Max Height:");
                        ui.add(
                            egui::DragValue::new(&mut settings.max_height)
                                .range(MIN_ATLAS_SIZE..=MAX_ATLAS_SIZE)
                                .speed(ATLAS_SIZE_DRAG_SPEED),
                        );
                    });
                    ui.checkbox(&mut settings.fixed_size, "Fixed Size");
                    ui.checkbox(&mut settings.power_of_two, "Power of Two");
                });

            // Packing section
            egui::CollapsingHeader::new("Packing")
                .default_open(true)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Algorithm:");
                        egui::ComboBox::from_id_salt("method")
                            .selected_text(settings.method.to_string())
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut settings.method,
                                    MaxRectsMethod::BestShortSideFit,
                                    "Best Short Side Fit",
                                );
                                ui.selectable_value(
                                    &mut settings.method,
                                    MaxRectsMethod::BestLongSideFit,
                                    "Best Long Side Fit",
                                );
                                ui.selectable_value(
                                    &mut settings.method,
                                    MaxRectsMethod::BestAreaFit,
                                    "Best Area Fit",
                                );
                                ui.selectable_value(
                                    &mut settings.method,
                                    MaxRectsMethod::BottomLeftRule,
                                    "Bottom Left Rule",
                                );
                                ui.selectable_value(
                                    &mut settings.method,
                                    MaxRectsMethod::ContactPointRule,
                                    "Contact Point Rule",
                                );
                            });
                    });

                    ui.checkbox(&mut settings.allow_rotation, "Allow Rotation");

                    ui.horizontal(|ui| {
                        ui.label("Padding:");
                        ui.add(egui::DragValue::new(&mut settings.padding).range(0..=MAX_PADDING));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Extrude:");
                        ui.add(egui::DragValue::new(&mut settings.extrude).range(0..=MAX_EXTRUDE));
                    });
                });

            // Optimization section
            egui::CollapsingHeader::new("Optimization")
                .default_open(false)
                .show(ui, |ui| {
                    ui.checkbox(&mut settings.allow_trim, "Allow Trim");

                    ui.horizontal(|ui| {
                        ui.label("Trim Mode:");
                        egui::ComboBox::from_id_salt("trim_mode")
                            .selected_text(settings.trim_mode.to_string())
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut settings.trim_mode,
                                    TrimMode::Trim,
                                    "Trim",
                                );
                                ui.selectable_value(
                                    &mut settings.trim_mode,
                                    TrimMode::Crop,
                                    "Crop",
                                );
                            });
                    });

                    ui.horizontal(|ui| {
                        ui.label("Alpha Threshold:");
                        ui.add(
                            egui::DragValue::new(&mut settings.alpha_threshold)
                                .range(u8::MIN..=u8::MAX),
                        );
                    });

                    ui.checkbox(&mut settings.detect_identical, "Detect Identical");
                });

            // Image Processing section
            egui::CollapsingHeader::new("Image Processing")
                .default_open(false)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Scale:");
                        ui.add(
                            egui::Slider::new(&mut settings.scale, MIN_SCALE..=MAX_SCALE)
                                .step_by(SCALE_STEP)
                                .text("scale"),
                        );
                    });

                    if (settings.scale - 1.0).abs() > f32::EPSILON {
                        ui.horizontal(|ui| {
                            ui.label("Scale Method:");
                            egui::ComboBox::from_id_salt("scale_method")
                                .selected_text(settings.scale_method.to_string())
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut settings.scale_method,
                                        ScaleMethod::NearestNeighbor,
                                        "Nearest Neighbor",
                                    );
                                    ui.selectable_value(
                                        &mut settings.scale_method,
                                        ScaleMethod::Bilinear,
                                        "Bilinear",
                                    );
                                    ui.selectable_value(
                                        &mut settings.scale_method,
                                        ScaleMethod::Hermite,
                                        "Hermite",
                                    );
                                    ui.selectable_value(
                                        &mut settings.scale_method,
                                        ScaleMethod::Bezier,
                                        "Bezier",
                                    );
                                });
                        });
                    }

                    ui.horizontal(|ui| {
                        ui.label("Filter:");
                        egui::ComboBox::from_id_salt("image_filter")
                            .selected_text(settings.filter.to_string())
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut settings.filter,
                                    ImageFilter::None,
                                    "None",
                                );
                                ui.selectable_value(
                                    &mut settings.filter,
                                    ImageFilter::Grayscale,
                                    "Grayscale",
                                );
                                ui.selectable_value(
                                    &mut settings.filter,
                                    ImageFilter::Mask,
                                    "Mask",
                                );
                            });
                    });
                });

            // Naming section
            egui::CollapsingHeader::new("Naming")
                .default_open(false)
                .show(ui, |ui| {
                    ui.checkbox(&mut settings.remove_file_extension, "Remove Extension");
                    ui.checkbox(&mut settings.prepend_folder_name, "Prepend Folder Name");
                });

            // Export Format section
            egui::CollapsingHeader::new("Export Format")
                .default_open(true)
                .show(ui, |ui| {
                    egui::ComboBox::from_id_salt("export_format")
                        .selected_text(settings.export_format.to_string())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut settings.export_format,
                                ExportFormat::JsonHash,
                                "JSON Hash",
                            );
                            ui.selectable_value(
                                &mut settings.export_format,
                                ExportFormat::JsonArray,
                                "JSON Array",
                            );
                            ui.selectable_value(
                                &mut settings.export_format,
                                ExportFormat::Xml,
                                "XML",
                            );
                            ui.selectable_value(
                                &mut settings.export_format,
                                ExportFormat::Phaser3,
                                "Phaser 3",
                            );
                            ui.selectable_value(
                                &mut settings.export_format,
                                ExportFormat::Godot,
                                "Godot",
                            );
                            ui.selectable_value(
                                &mut settings.export_format,
                                ExportFormat::Cocos2d,
                                "Cocos2d",
                            );
                            ui.selectable_value(
                                &mut settings.export_format,
                                ExportFormat::Css,
                                "CSS",
                            );
                            ui.selectable_value(
                                &mut settings.export_format,
                                ExportFormat::Pixi,
                                "Pixi",
                            );
                        });
                });
        });
}

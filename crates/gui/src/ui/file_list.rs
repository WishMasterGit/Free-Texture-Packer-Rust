use egui::{ScrollArea, Ui};

use free_texture_packer_core::packer::types::SpriteEntry;

/// Returns the index to remove if the user right-clicked Remove,
/// and the newly selected index if selection changed.
pub struct FileListResult {
    pub remove_index: Option<usize>,
    pub selected_index: Option<usize>,
}

pub fn show(ui: &mut Ui, sprites: &[SpriteEntry], selected: Option<usize>) -> FileListResult {
    let mut result = FileListResult {
        remove_index: None,
        selected_index: None,
    };

    if sprites.is_empty() {
        ui.centered_and_justified(|ui| {
            ui.label("No sprites loaded.\nUse 'Add Files' or drag & drop images.");
        });
        return result;
    }

    ui.label(format!("{} sprite(s)", sprites.len()));
    ui.separator();

    ScrollArea::vertical()
        .id_salt("file_list_scroll")
        .show(ui, |ui| {
            for (i, sprite) in sprites.iter().enumerate() {
                let is_selected = selected == Some(i);

                let response = ui.selectable_label(is_selected, &sprite.name);

                if response.clicked() {
                    result.selected_index = Some(i);
                }

                response.context_menu(|ui| {
                    if ui.button("Remove").clicked() {
                        result.remove_index = Some(i);
                        ui.close_menu();
                    }
                });
            }
        });

    result
}

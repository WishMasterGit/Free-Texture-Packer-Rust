use egui::Ui;

#[derive(Default)]
pub struct ToolbarActions {
    pub add_files: bool,
    pub add_folder: bool,
    pub pack: bool,
    pub export: bool,
    pub clear: bool,
    pub open_project: bool,
    pub save_project: bool,
}

pub fn show(ui: &mut Ui, status: &str, has_atlases: bool) -> ToolbarActions {
    let mut actions = ToolbarActions::default();

    ui.horizontal(|ui| {
        if ui.button("📁 Add Files").clicked() {
            actions.add_files = true;
        }
        if ui.button("📂 Add Folder").clicked() {
            actions.add_folder = true;
        }
        ui.separator();
        if ui.button("📂 Open Project").clicked() {
            actions.open_project = true;
        }
        if ui.button("💾 Save Project").clicked() {
            actions.save_project = true;
        }
        ui.separator();
        if ui.button("⚙ Pack").clicked() {
            actions.pack = true;
        }
        if ui
            .add_enabled(has_atlases, egui::Button::new("💾 Export"))
            .clicked()
        {
            actions.export = true;
        }
        ui.separator();
        if ui.button("🗑 Clear").clicked() {
            actions.clear = true;
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(status);
        });
    });

    actions
}

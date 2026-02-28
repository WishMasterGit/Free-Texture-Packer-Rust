mod app;
mod ui;

use eframe::egui;

/// Default width of the application window in logical pixels.
const DEFAULT_WINDOW_WIDTH: f32 = 1280.0;

/// Default height of the application window in logical pixels.
const DEFAULT_WINDOW_HEIGHT: f32 = 800.0;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Free Texture Packer")
            .with_inner_size([DEFAULT_WINDOW_WIDTH, DEFAULT_WINDOW_HEIGHT])
            .with_drag_and_drop(true),
        ..Default::default()
    };

    eframe::run_native(
        "Free Texture Packer",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}

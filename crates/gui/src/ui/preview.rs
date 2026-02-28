use egui::{pos2, Color32, Rect, Stroke, StrokeKind, TextureHandle, Ui, Vec2};

use free_texture_packer_core::packer::types::PackedSprite;

/// Minimum zoom level (5 %).
const MIN_ZOOM: f32 = 0.05;

/// Maximum zoom level (1600 %).
const MAX_ZOOM: f32 = 16.0;

/// Multiplicative step applied per scroll tick when zooming in.
const ZOOM_STEP_FACTOR: f32 = 1.1;

/// Height reserved for the zoom controls row when computing "Fit" scale.
const ZOOM_CONTROLS_HEIGHT: f32 = 60.0;

/// Side length of each checkerboard cell in logical pixels.
const CHECKERBOARD_CELL_SIZE: f32 = 8.0;

/// Stroke width for the atlas border.
const ATLAS_BORDER_WIDTH: f32 = 1.0;

/// Stroke width for the selected-sprite highlight.
const HIGHLIGHT_STROKE_WIDTH: f32 = 2.0;

pub struct PreviewActions {
    pub prev_page: bool,
    pub next_page: bool,
}

pub fn show(
    ui: &mut Ui,
    atlas_textures: &[TextureHandle],
    sprites: &[Vec<PackedSprite>],
    current_page: &mut usize,
    zoom: &mut f32,
    pan: &mut Vec2,
    selected_sprite: Option<usize>,
) -> PreviewActions {
    let mut actions = PreviewActions {
        prev_page: false,
        next_page: false,
    };

    if atlas_textures.is_empty() {
        ui.centered_and_justified(|ui| {
            ui.heading("Drop images here or use Add Files");
            ui.label("Then click Pack to generate the atlas.");
        });
        return actions;
    }

    // Page navigation
    if atlas_textures.len() > 1 {
        ui.horizontal(|ui| {
            if ui.button("◀ Prev").clicked() && *current_page > 0 {
                actions.prev_page = true;
            }
            ui.label(format!(
                "Page {} / {}",
                *current_page + 1,
                atlas_textures.len()
            ));
            if ui.button("Next ▶").clicked() && *current_page < atlas_textures.len() - 1 {
                actions.next_page = true;
            }
        });
        ui.separator();
    }

    let page = (*current_page).min(atlas_textures.len().saturating_sub(1));
    let texture = &atlas_textures[page];
    let tex_size = texture.size_vec2();

    // Zoom controls
    ui.horizontal(|ui| {
        ui.label(format!("Zoom: {:.0}%", *zoom * 100.0));
        if ui.small_button("100%").clicked() {
            *zoom = 1.0;
            *pan = Vec2::ZERO;
        }
        if ui.small_button("Fit").clicked() {
            let available = ui.available_size();
            let scale_x = available.x / tex_size.x;
            let scale_y = (available.y - ZOOM_CONTROLS_HEIGHT) / tex_size.y;
            *zoom = scale_x.min(scale_y).min(1.0);
            *pan = Vec2::ZERO;
        }
    });

    let canvas_size = ui.available_size();
    let (response, painter) = ui.allocate_painter(canvas_size, egui::Sense::drag());

    // Scroll-to-zoom
    let scroll_delta = ui.input(|i| i.smooth_scroll_delta.y);
    if response.hovered() && scroll_delta != 0.0 {
        let zoom_factor = if scroll_delta > 0.0 {
            ZOOM_STEP_FACTOR
        } else {
            1.0 / ZOOM_STEP_FACTOR
        };
        *zoom = (*zoom * zoom_factor).clamp(MIN_ZOOM, MAX_ZOOM);
    }

    // Pan via drag
    if response.dragged() {
        *pan += response.drag_delta();
    }

    // Background
    painter.rect_filled(response.rect, 0.0, Color32::from_gray(40));

    let img_display_size = tex_size * *zoom;
    let center = response.rect.center() + *pan;
    let img_rect = Rect::from_center_size(center, img_display_size);

    draw_checkerboard(&painter, img_rect);

    painter.image(
        texture.id(),
        img_rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );

    painter.rect_stroke(
        img_rect,
        0.0,
        Stroke::new(ATLAS_BORDER_WIDTH, Color32::from_gray(120)),
        StrokeKind::Middle,
    );

    // Highlight selected sprite
    if let Some(sel) = selected_sprite {
        if let Some(page_sprites) = sprites.get(page) {
            if let Some(sprite) = page_sprites.get(sel) {
                let frame = &sprite.frame;
                let sx = img_rect.min.x + frame.x as f32 * *zoom;
                let sy = img_rect.min.y + frame.y as f32 * *zoom;
                let sw = frame.w as f32 * *zoom;
                let sh = frame.h as f32 * *zoom;
                let highlight_rect = Rect::from_min_size(pos2(sx, sy), Vec2::new(sw, sh));
                painter.rect_stroke(
                    highlight_rect,
                    0.0,
                    Stroke::new(HIGHLIGHT_STROKE_WIDTH, Color32::YELLOW),
                    StrokeKind::Middle,
                );
            }
        }
    }

    actions
}

fn draw_checkerboard(painter: &egui::Painter, rect: Rect) {
    let cols = ((rect.width() / CHECKERBOARD_CELL_SIZE).ceil() as i32).max(1);
    let rows = ((rect.height() / CHECKERBOARD_CELL_SIZE).ceil() as i32).max(1);

    for row in 0..rows {
        for col in 0..cols {
            let x = rect.min.x + col as f32 * CHECKERBOARD_CELL_SIZE;
            let y = rect.min.y + row as f32 * CHECKERBOARD_CELL_SIZE;
            let w = CHECKERBOARD_CELL_SIZE.min(rect.max.x - x);
            let h = CHECKERBOARD_CELL_SIZE.min(rect.max.y - y);
            if w <= 0.0 || h <= 0.0 {
                continue;
            }
            let color = if (row + col) % 2 == 0 {
                Color32::from_gray(180)
            } else {
                Color32::from_gray(140)
            };
            let cell = Rect::from_min_size(pos2(x, y), Vec2::new(w, h));
            painter.rect_filled(cell, 0.0, color);
        }
    }
}

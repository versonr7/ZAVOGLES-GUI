#![no_std]
#![allow(warnings)]

use core::sync::atomic::{AtomicI32, Ordering};

use za_gles::font::{draw_text, BitmapFont};
use za_gles::BatchRenderer;
use za_math::{Color, Rect};

// ===== Helper: Draw clean 1px border outline (zero-alloc, 4 quads) =====
fn draw_rect_outline<const V: usize, const I: usize>(
    batch: &mut BatchRenderer<V, I>,
    r: Rect,
    thickness: f32,
    color: Color,
) {
    let w = r.max.x - r.min.x;
    let h = r.max.y - r.min.y;
    let uv = Rect::from_coords(0.0, 0.0, 1.0, 1.0);
    // Top
    batch.draw_quad(Rect::from_coords(r.min.x, r.min.y, w, thickness), uv, color);
    // Bottom
    batch.draw_quad(
        Rect::from_coords(r.min.x, r.max.y - thickness, w, thickness),
        uv,
        color,
    );
    // Left
    batch.draw_quad(Rect::from_coords(r.min.x, r.min.y, thickness, h), uv, color);
    // Right
    batch.draw_quad(
        Rect::from_coords(r.max.x - thickness, r.min.y, thickness, h),
        uv,
        color,
    );
}

// ===== حالة الواجهة (0 = Games, 1 = Media, 2 = Settings) =====
pub struct XmbState {
    selected: AtomicI32,
}

impl XmbState {
    pub const fn new() -> Self {
        Self {
            selected: AtomicI32::new(0), // Default: Games (PS5 style)
        }
    }

    pub fn get_selected(&self) -> i32 {
        self.selected.load(Ordering::Acquire)
    }

    pub fn set_selected(&self, index: i32) {
        self.selected.store(index, Ordering::Release);
    }

    pub fn handle_touch(&self, x: f32, screen_width: f32) {
        if x < screen_width * 0.33 {
            self.set_selected(0); // Games
        } else if x < screen_width * 0.66 {
            self.set_selected(1); // Media
        } else {
            self.set_selected(2); // Settings
        }
    }
}

// Kept for backward compatibility (drawn by BackdropRenderer now)
pub fn draw_background<const V: usize, const I: usize>(
    _batch: &mut BatchRenderer<V, I>,
    _time: f32,
    _w: f32,
    _h: f32,
) {
}

pub fn draw_wave<const V: usize, const I: usize>(
    _batch: &mut BatchRenderer<V, I>,
    _time: f32,
    _w: f32,
    _h: f32,
) {
}

// ===== PS5-style Panels, Tiles, Borders & Play Pill =====
pub fn draw_xmb_buttons<const V: usize, const I: usize>(
    batch: &mut BatchRenderer<V, I>,
    state: &XmbState,
    w: f32,
    h: f32,
) {
    let tab = state.get_selected();
    let uv = Rect::from_coords(0.0, 0.0, 1.0, 1.0);
    let pad_x = w * 0.055;
    let top_y = h * 0.075;

    // Active top-bar underline (PS5 style)
    let line_h = (h * 0.004).max(2.0);
    match tab {
        0 => batch.draw_quad(
            Rect::from_coords(pad_x, top_y + h * 0.052, w * 0.072, line_h),
            uv,
            Color::new(0.96, 0.97, 0.99, 0.95),
        ),
        1 => batch.draw_quad(
            Rect::from_coords(pad_x + w * 0.115, top_y + h * 0.052, w * 0.068, line_h),
            uv,
            Color::new(0.96, 0.97, 0.99, 0.95),
        ),
        _ => batch.draw_quad(
            Rect::from_coords(w - pad_x - w * 0.09, top_y + h * 0.052, w * 0.09, line_h),
            uv,
            Color::new(0.96, 0.97, 0.99, 0.95),
        ),
    }

    if tab == 0 {
        // --- GAMES: PS5 Horizontal Icon Row ---
        let row_y = h * 0.175;
        let sel_size = h * 0.145;
        let small_size = h * 0.112;
        let gap = w * 0.015;
        let mut cursor_x = pad_x;

        let tile_colors = [
            Color::new(0.11, 0.18, 0.30, 0.85), // Collect
            Color::new(0.10, 0.22, 0.19, 0.82), // Pitfall
            Color::new(0.24, 0.17, 0.11, 0.82), // Combat
            Color::new(0.10, 0.21, 0.27, 0.82), // River Raid
            Color::new(0.19, 0.14, 0.25, 0.82), // Space Invaders
            Color::new(0.14, 0.16, 0.20, 0.55), // + ROM
        ];

        for (i, c) in tile_colors.iter().enumerate() {
            let is_sel = i == 0;
            let sz = if is_sel { sel_size } else { small_size };
            let r = Rect::from_coords(cursor_x, row_y, sz, sz);
            batch.draw_quad(r, uv, *c);

            if is_sel {
                draw_rect_outline(batch, r, 2.5, Color::new(0.96, 0.97, 1.0, 0.92));
            } else {
                draw_rect_outline(batch, r, 1.0, Color::new(1.0, 1.0, 1.0, 0.16));
            }
            cursor_x += sz + gap;
        }

        // Play pill button (bottom-left)
        let play_r = Rect::from_coords(pad_x, h * 0.80, w * 0.165, h * 0.072);
        batch.draw_quad(play_r, uv, Color::new(0.95, 0.96, 0.98, 0.94));

        // Subtle metadata / compatibility card (bottom-right)
        let card_w = w * 0.30;
        let card_h = h * 0.115;
        let card_r = Rect::from_coords(w - pad_x - card_w, h * 0.77, card_w, card_h);
        batch.draw_quad(card_r, uv, Color::new(0.06, 0.08, 0.11, 0.56));
        draw_rect_outline(batch, card_r, 1.0, Color::new(1.0, 1.0, 1.0, 0.14));
    } else if tab == 1 {
        // --- MEDIA: Minimal Save States Card ---
        let card_r = Rect::from_coords(pad_x, h * 0.24, w * 0.34, h * 0.22);
        batch.draw_quad(card_r, uv, Color::new(0.07, 0.09, 0.12, 0.58));
        draw_rect_outline(batch, card_r, 1.5, Color::new(1.0, 1.0, 1.0, 0.25));
    } else {
        // --- SETTINGS: PS5 Vertical List Rows ---
        let list_x = pad_x + w * 0.04;
        let list_w = w * 0.56;
        let start_y = h * 0.26;
        let row_h = h * 0.095;

        for i in 0..5 {
            let ry = start_y + (i as f32) * row_h;
            let r = Rect::from_coords(list_x, ry, list_w, row_h - 4.0);
            if i == 0 {
                batch.draw_quad(r, uv, Color::new(1.0, 1.0, 1.0, 0.06));
                draw_rect_outline(batch, r, 1.5, Color::new(1.0, 1.0, 1.0, 0.72));
            } else {
                // Subtle separator line
                batch.draw_quad(
                    Rect::from_coords(list_x, ry + row_h - 5.0, list_w, 1.0),
                    uv,
                    Color::new(1.0, 1.0, 1.0, 0.10),
                );
            }
        }
    }
}

// ===== PS5-style MSDF Typography =====
pub fn draw_xmb_text<const V: usize, const I: usize>(
    batch: &mut BatchRenderer<V, I>,
    state: &XmbState,
    font: &BitmapFont,
    w: f32,
    h: f32,
) {
    let tab = state.get_selected();
    let pad_x = w * 0.055;
    let top_y = h * 0.075;

    let white = Color::new(0.96, 0.97, 0.99, 1.0);
    let muted = Color::new(0.68, 0.72, 0.78, 0.75);
    let soft = Color::new(0.84, 0.87, 0.92, 0.88);
    let dark = Color::new(0.06, 0.08, 0.11, 1.0);

    // Top navigation bar
    let nav_scale = (h * 0.036) / font.line_height;
    batch.px_range = 8.0 * nav_scale;

    draw_text(batch, font, "Games", pad_x, top_y, nav_scale, if tab == 0 { white } else { muted });
    draw_text(
        batch,
        font,
        "Media",
        pad_x + w * 0.115,
        top_y,
        nav_scale,
        if tab == 1 { white } else { muted },
    );

    let settings_w = font.measure_text("Settings", nav_scale);
    draw_text(
        batch,
        font,
        "Settings",
        w - pad_x - settings_w,
        top_y,
        nav_scale,
        if tab == 2 { white } else { muted },
    );

    if tab == 0 {
        // Selected game caption under icon row
        let sub_scale = (h * 0.028) / font.line_height;
        batch.px_range = 8.0 * sub_scale;
        draw_text(batch, font, "Collect  |  Atari 2600", pad_x, h * 0.345, sub_scale, soft);

        // + ROM label on last tile
        let small_size = h * 0.112;
        let sel_size = h * 0.145;
        let gap = w * 0.015;
        let rom_x = pad_x + sel_size + small_size * 4.0 + gap * 5.0 + small_size * 0.22;
        draw_text(batch, font, "+ ROM", rom_x, h * 0.175 + small_size * 0.36, sub_scale * 0.9, soft);

        // Hero title
        let title_scale = (h * 0.085) / font.line_height;
        batch.px_range = 8.0 * title_scale;
        draw_text(batch, font, "Collect", pad_x, h * 0.635, title_scale, white);

        // Hero subtitle
        let body_scale = (h * 0.028) / font.line_height;
        batch.px_range = 8.0 * body_scale;
        draw_text(
            batch,
            font,
            "Native Rust  -  AAudio 44.1kHz",
            pad_x,
            h * 0.735,
            body_scale,
            muted,
        );

        // Play button text (centered inside pill)
        let play_scale = (h * 0.036) / font.line_height;
        batch.px_range = 8.0 * play_scale;
        let play_w = font.measure_text("Play", play_scale);
        let play_x = pad_x + (w * 0.165 - play_w) * 0.5;
        let play_y = h * 0.80 + (h * 0.072 - font.line_height * play_scale) * 0.5;
        draw_text(batch, font, "Play", play_x, play_y, play_scale, dark);

        // Compatibility card text (bottom-right)
        let card_x = w - pad_x - w * 0.30 + w * 0.022;
        let card_scale = (h * 0.024) / font.line_height;
        let val_scale = (h * 0.032) / font.line_height;
        batch.px_range = 8.0 * card_scale;
        draw_text(batch, font, "Compatibility", card_x, h * 0.79, card_scale, muted);
        draw_text(batch, font, "ROM Size", card_x + w * 0.16, h * 0.79, card_scale, muted);

        batch.px_range = 8.0 * val_scale;
        draw_text(batch, font, "Playable", card_x, h * 0.828, val_scale, white);
        draw_text(batch, font, "4 KB", card_x + w * 0.16, h * 0.828, val_scale, white);
    } else if tab == 1 {
        // --- MEDIA ---
        let heading_scale = (h * 0.052) / font.line_height;
        let body_scale = (h * 0.030) / font.line_height;
        batch.px_range = 8.0 * heading_scale;
        draw_text(batch, font, "Media", pad_x, h * 0.16, heading_scale, white);

        batch.px_range = 8.0 * body_scale;
        draw_text(batch, font, "Save States", pad_x + w * 0.025, h * 0.285, body_scale, white);
        draw_text(
            batch,
            font,
            "Zero-alloc snapshots (coming soon)",
            pad_x + w * 0.025,
            h * 0.345,
            body_scale * 0.82,
            muted,
        );
    } else {
        // --- SETTINGS (PS5 white & gray) ---
        let heading_scale = (h * 0.052) / font.line_height;
        let row_scale = (h * 0.034) / font.line_height;
        let list_x = pad_x + w * 0.04 + w * 0.022;
        let start_y = h * 0.26;
        let row_h = h * 0.095;

        batch.px_range = 8.0 * heading_scale;
        draw_text(batch, font, "Settings", pad_x + w * 0.04, h * 0.16, heading_scale, white);

        let items = [
            "Theme:  Frost Gray / OLED Black",
            "Wave & Particles",
            "FPS Overlay",
            "Audio (AAudio)",
            "System",
        ];

        batch.px_range = 8.0 * row_scale;
        for (i, label) in items.iter().enumerate() {
            let ry = start_y + (i as f32) * row_h + (row_h - font.line_height * row_scale) * 0.42;
            draw_text(
                batch,
                font,
                label,
                list_x,
                ry,
                row_scale,
                if i == 0 { white } else { soft },
            );
        }
    }
}

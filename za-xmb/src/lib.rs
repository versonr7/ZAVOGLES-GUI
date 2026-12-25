#![no_std]
#![allow(warnings)]

use core::sync::atomic::{AtomicBool, AtomicI32, Ordering};

use za_gles::font::{draw_text, BitmapFont};
use za_gles::{BatchRenderer, RoundedRenderer};
use za_math::{Color, Mat4, Rect};

// ===== Game Library Metadata (no_std, zero-alloc) =====
pub struct GameEntry {
    pub title: &'static str,
    pub system: &'static str,
    pub subtitle: &'static str,
    pub rom_size: &'static str,
    pub play_time: &'static str,
    pub tile_color: Color,
}

pub const GAMES: [GameEntry; 5] = [
    GameEntry {
        title: "Collect",
        system: "Atari 2600",
        subtitle: "Native Rust  -  AAudio 44.1kHz",
        rom_size: "4 KB",
        play_time: "0m",
        tile_color: Color::new(0.11, 0.18, 0.30, 0.88),
    },
    GameEntry {
        title: "Pitfall!",
        system: "Atari 2600",
        subtitle: "Multi-screen playfield & sprites",
        rom_size: "4 KB",
        play_time: "0m",
        tile_color: Color::new(0.10, 0.22, 0.19, 0.84),
    },
    GameEntry {
        title: "Combat",
        system: "Atari 2600",
        subtitle: "2-player tanks & biplanes",
        rom_size: "2 KB",
        play_time: "0m",
        tile_color: Color::new(0.24, 0.17, 0.11, 0.84),
    },
    GameEntry {
        title: "River Raid",
        system: "Atari 2600",
        subtitle: "Vertical scrolling jet shooter",
        rom_size: "4 KB",
        play_time: "0m",
        tile_color: Color::new(0.10, 0.21, 0.27, 0.84),
    },
    GameEntry {
        title: "Space Invaders",
        system: "Atari 2600",
        subtitle: "Classic arcade poly-counter audio",
        rom_size: "4 KB",
        play_time: "0m",
        tile_color: Color::new(0.19, 0.14, 0.25, 0.84),
    },
];

pub enum TouchAction {
    None,
    TabChanged(i32),
    GameSelected(i32),
    PlayGame(i32),
    ImportRom,
    SettingChanged(i32),
}

// ===== حالة الواجهة =====
pub struct XmbState {
    selected: AtomicI32,       // 0 = Games, 1 = Media, 2 = Settings
    game_idx: AtomicI32,       // 0..GAMES.len()
    setting_idx: AtomicI32,    // 0..5
    theme_oled: AtomicBool,    // false = Frost Gray, true = Pure Black OLED
    wave_level: AtomicI32,     // 0=Off, 1=50%, 2=100%, 3=140%
    particle_level: AtomicI32, // 0=Off, 1=35%, 2=70%, 3=100%
    fps_overlay: AtomicBool,   // false=OFF, true=ON
    grid_mode: AtomicBool,     // false = PS5 Row, true = Spacious Grid
}

impl XmbState {
    pub const fn new() -> Self {
        Self {
            selected: AtomicI32::new(0),
            game_idx: AtomicI32::new(0),
            setting_idx: AtomicI32::new(0),
            theme_oled: AtomicBool::new(false),
            wave_level: AtomicI32::new(2),
            particle_level: AtomicI32::new(2),
            fps_overlay: AtomicBool::new(false),
            grid_mode: AtomicBool::new(false),
        }
    }

    pub fn get_selected(&self) -> i32 {
        self.selected.load(Ordering::Acquire)
    }

    pub fn set_selected(&self, index: i32) {
        self.selected.store(index.clamp(0, 2), Ordering::Release);
    }

    pub fn get_game_idx(&self) -> usize {
        let i = self.game_idx.load(Ordering::Acquire).clamp(0, (GAMES.len() - 1) as i32);
        i as usize
    }

    pub fn get_setting_idx(&self) -> usize {
        self.setting_idx.load(Ordering::Acquire).clamp(0, 4) as usize
    }

    pub fn is_oled(&self) -> bool {
        self.theme_oled.load(Ordering::Acquire)
    }

    pub fn is_grid(&self) -> bool {
        self.grid_mode.load(Ordering::Acquire)
    }

    pub fn wave_amp(&self) -> f32 {
        match self.wave_level.load(Ordering::Acquire) {
            0 => 0.0,
            1 => 0.5,
            2 => 1.0,
            _ => 1.4,
        }
    }

    pub fn wave_label(&self) -> &'static str {
        match self.wave_level.load(Ordering::Acquire) {
            0 => "Off",
            1 => "50%",
            2 => "100%",
            _ => "140%",
        }
    }

    pub fn particle_density(&self) -> f32 {
        match self.particle_level.load(Ordering::Acquire) {
            0 => 0.0,
            1 => 0.35,
            2 => 0.70,
            _ => 1.0,
        }
    }

    pub fn particle_label(&self) -> &'static str {
        match self.particle_level.load(Ordering::Acquire) {
            0 => "Off",
            1 => "35%",
            2 => "70%",
            _ => "100%",
        }
    }

    pub fn fps_overlay(&self) -> bool {
        self.fps_overlay.load(Ordering::Acquire)
    }

    pub fn handle_touch(&self, x: f32, screen_width: f32) {
        if x < screen_width * 0.33 {
            self.set_selected(0);
        } else if x < screen_width * 0.66 {
            self.set_selected(1);
        } else {
            self.set_selected(2);
        }
    }

    pub fn handle_touch_xy(&self, x: f32, y: f32, w: f32, h: f32) -> TouchAction {
        if w <= 0.0 || h <= 0.0 {
            return TouchAction::None;
        }
        let pad_x = w * 0.055;

        // 1. Top bar tabs + Row/Grid toggle
        if y < h * 0.155 {
            if x < pad_x + w * 0.105 {
                self.set_selected(0);
                return TouchAction::TabChanged(0);
            } else if x < pad_x + w * 0.235 {
                self.set_selected(1);
                return TouchAction::TabChanged(1);
            } else if x > w - pad_x - w * 0.25 && x < w - pad_x - w * 0.13 {
                let next = !self.grid_mode.load(Ordering::Acquire);
                self.grid_mode.store(next, Ordering::Release);
                self.set_selected(0);
                return TouchAction::TabChanged(0);
            } else if x >= w - pad_x - w * 0.13 {
                self.set_selected(2);
                return TouchAction::TabChanged(2);
            }
            return TouchAction::None;
        }

        let tab = self.get_selected();

        // 2. Games view hit-testing
        if tab == 0 {
            let sel_game = self.get_game_idx();

                        if self.is_grid() {
                // Spacious 3-column Grid hit-testing (all 5 games + "+ ROM" in 2 rows)
                let cols = 3usize;
                let grid_y = h * 0.20;
                let gap_x = w * 0.020;
                let gap_y = h * 0.032;
                let card_w = (w - pad_x * 2.0 - gap_x * 2.0) / 3.0;
                let card_h = h * 0.22;

                for i in 0..=GAMES.len() {
                    let col = i % cols;
                    let row = i / cols;
                    let cx = pad_x + (col as f32) * (card_w + gap_x);
                    let cy = grid_y + (row as f32) * (card_h + gap_y);
                    if x >= cx && x <= cx + card_w && y >= cy && y <= cy + card_h {
                        if i < GAMES.len() {
                            if sel_game == i {
                                return TouchAction::PlayGame(i as i32);
                            }
                            self.game_idx.store(i as i32, Ordering::Release);
                            return TouchAction::GameSelected(i as i32);
                        } else {
                            return TouchAction::ImportRom;
                        }
                    }
                }
            } else {
                // PS5 Horizontal Row hit-testing
                let row_y = h * 0.175;
                let sel_size = h * 0.145;
                let small_size = h * 0.112;
                let gap = w * 0.015;

                if y >= row_y - 8.0 && y <= row_y + sel_size + 10.0 {
                    let mut cx = pad_x;
                    for i in 0..=GAMES.len() {
                        let sz = if i == sel_game { sel_size } else { small_size };
                        if x >= cx && x <= cx + sz {
                            if i < GAMES.len() {
                                self.game_idx.store(i as i32, Ordering::Release);
                                return TouchAction::GameSelected(i as i32);
                            } else {
                                return TouchAction::ImportRom;
                            }
                        }
                        cx += sz + gap;
                    }
                }

                // Play pill button
                let play_h = h * 0.074;
                let play_x = pad_x;
                let play_y = h * 0.80;
                let play_w = w * 0.17;
                if x >= play_x && x <= play_x + play_w && y >= play_y - 6.0 && y <= play_y + play_h + 6.0 {
                    return TouchAction::PlayGame(sel_game as i32);
                }
            }
        } else if tab == 2 {
            // 3. Settings vertical list hit-testing
            let list_x = pad_x + w * 0.04;
            let list_w = w * 0.56;
            let start_y = h * 0.26;
            let row_h = h * 0.095;

            if x >= list_x && x <= list_x + list_w && y >= start_y && y <= start_y + row_h * 5.0 {
                let idx = ((y - start_y) / row_h) as i32;
                let idx = idx.clamp(0, 4);
                self.setting_idx.store(idx, Ordering::Release);
                match idx {
                    0 => {
                        let next = !self.theme_oled.load(Ordering::Acquire);
                        self.theme_oled.store(next, Ordering::Release);
                    }
                    1 => {
                        let next = (self.wave_level.load(Ordering::Acquire) + 1) % 4;
                        self.wave_level.store(next, Ordering::Release);
                    }
                    2 => {
                        let next = (self.particle_level.load(Ordering::Acquire) + 1) % 4;
                        self.particle_level.store(next, Ordering::Release);
                    }
                    3 => {
                        let next = !self.fps_overlay.load(Ordering::Acquire);
                        self.fps_overlay.store(next, Ordering::Release);
                    }
                    _ => {}
                }
                return TouchAction::SettingChanged(idx);
            }
        }

        TouchAction::None
    }
}

// Kept for backward compatibility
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

pub fn draw_xmb_buttons<const V: usize, const I: usize>(
    _batch: &mut BatchRenderer<V, I>,
    _state: &XmbState,
    _w: f32,
    _h: f32,
) {
}

// ===== PS5-style SDF Rounded Panels, Tiles, Grid Cards & Play Pill =====
pub fn draw_xmb_rounded(
    rounded: &RoundedRenderer,
    matrix: &Mat4,
    state: &XmbState,
    w: f32,
    h: f32,
) {
    let tab = state.get_selected();
    let pad_x = w * 0.055;
    let top_y = h * 0.075;
    let no_border = Color::new(0.0, 0.0, 0.0, 0.0);

    // Active top-bar rounded underline pill
    let line_h = (h * 0.005).max(3.0);
    let line_color = Color::new(0.96, 0.97, 0.99, 0.95);
    match tab {
        0 => rounded.draw_rect(
            matrix,
            Rect::from_coords(pad_x, top_y + h * 0.052, w * 0.072, line_h),
            line_h * 0.5,
            line_color,
            0.0,
            no_border,
        ),
        1 => rounded.draw_rect(
            matrix,
            Rect::from_coords(pad_x + w * 0.115, top_y + h * 0.052, w * 0.068, line_h),
            line_h * 0.5,
            line_color,
            0.0,
            no_border,
        ),
        _ => rounded.draw_rect(
            matrix,
            Rect::from_coords(w - pad_x - w * 0.09, top_y + h * 0.052, w * 0.09, line_h),
            line_h * 0.5,
            line_color,
            0.0,
            no_border,
        ),
    }

    // Top-right subtle pill for Grid/Row toggle
    let toggle_w = w * 0.085;
    let toggle_h = h * 0.046;
    let toggle_x = w - pad_x - w * 0.225;
    let toggle_y = top_y - h * 0.004;
    rounded.draw_rect(
        matrix,
        Rect::from_coords(toggle_x, toggle_y, toggle_w, toggle_h),
        toggle_h * 0.5,
        if state.is_grid() {
            Color::new(1.0, 1.0, 1.0, 0.18)
        } else {
            Color::new(1.0, 1.0, 1.0, 0.08)
        },
        1.2,
        Color::new(1.0, 1.0, 1.0, 0.28),
    );

    if tab == 0 {
        let sel_game = state.get_game_idx();

                if state.is_grid() {
            // --- SPACIOUS 3-COLUMN GRID (2 clean rows, room for the wave below) ---
            let cols = 3usize;
            let grid_y = h * 0.20;
            let gap_x = w * 0.020;
            let gap_y = h * 0.032;
            let card_w = (w - pad_x * 2.0 - gap_x * 2.0) / 3.0;
            let card_h = h * 0.22;

            for i in 0..=GAMES.len() {
                let col = i % cols;
                let row = i / cols;
                let cx = pad_x + (col as f32) * (card_w + gap_x);
                let cy = grid_y + (row as f32) * (card_h + gap_y);
                let is_sel = i == sel_game;

                rounded.draw_rect(
                    matrix,
                    Rect::from_coords(cx, cy, card_w, card_h),
                    h * 0.024,
                    Color::new(0.07, 0.09, 0.13, 0.62),
                    if is_sel { 2.4 } else { 1.2 },
                    if is_sel {
                        Color::new(0.96, 0.97, 1.0, 0.92)
                    } else {
                        Color::new(1.0, 1.0, 1.0, 0.14)
                    },
                );

                // Inner square icon badge
                let icon_sz = card_h * 0.56;
                let icon_x = cx + card_h * 0.16;
                let icon_y = cy + (card_h - icon_sz) * 0.5;
                let icon_col = if i < GAMES.len() {
                    GAMES[i].tile_color
                } else {
                    Color::new(0.14, 0.16, 0.20, 0.65)
                };
                rounded.draw_rect(
                    matrix,
                    Rect::from_coords(icon_x, icon_y, icon_sz, icon_sz),
                    icon_sz * 0.22,
                    icon_col,
                    1.0,
                    Color::new(1.0, 1.0, 1.0, 0.20),
                );
            }
        } else {
            // --- PS5 HORIZONTAL ROUNDED ICON ROW ---
            let row_y = h * 0.175;
            let sel_size = h * 0.145;
            let small_size = h * 0.112;
            let gap = w * 0.015;
            let mut cursor_x = pad_x;

            for i in 0..=GAMES.len() {
                let is_sel = i == sel_game;
                let sz = if is_sel { sel_size } else { small_size };
                let r = Rect::from_coords(cursor_x, row_y, sz, sz);
                let radius = sz * 0.20;
                let fill = if i < GAMES.len() {
                    GAMES[i].tile_color
                } else {
                    Color::new(0.14, 0.16, 0.20, 0.55)
                };

                rounded.draw_rect(
                    matrix,
                    r,
                    radius,
                    fill,
                    if is_sel { 2.6 } else { 1.2 },
                    if is_sel {
                        Color::new(0.96, 0.97, 1.0, 0.92)
                    } else {
                        Color::new(1.0, 1.0, 1.0, 0.18)
                    },
                );
                cursor_x += sz + gap;
            }

            // Play true pill button (bottom-left)
            let play_h = h * 0.074;
            let play_r = Rect::from_coords(pad_x, h * 0.80, w * 0.17, play_h);
            rounded.draw_rect(
                matrix,
                play_r,
                play_h * 0.5,
                Color::new(0.95, 0.96, 0.98, 0.95),
                0.0,
                no_border,
            );

            // Rounded glass local stats card (bottom-right)
            let card_w = w * 0.30;
            let card_h = h * 0.118;
            let card_r = Rect::from_coords(w - pad_x - card_w, h * 0.77, card_w, card_h);
            rounded.draw_rect(
                matrix,
                card_r,
                h * 0.022,
                Color::new(0.06, 0.08, 0.11, 0.58),
                1.2,
                Color::new(1.0, 1.0, 1.0, 0.15),
            );
        }
    } else if tab == 1 {
        // --- MEDIA: Minimal Rounded Save States Card ---
        let card_r = Rect::from_coords(pad_x, h * 0.24, w * 0.36, h * 0.22);
        rounded.draw_rect(
            matrix,
            card_r,
            h * 0.024,
            Color::new(0.07, 0.09, 0.12, 0.60),
            1.4,
            Color::new(1.0, 1.0, 1.0, 0.24),
        );
    } else {
        // --- SETTINGS: PS5 Vertical Rounded Focus List ---
        let list_x = pad_x + w * 0.04;
        let list_w = w * 0.56;
        let start_y = h * 0.26;
        let row_h = h * 0.095;
        let sel_row = state.get_setting_idx();

        for i in 0..5 {
            let ry = start_y + (i as f32) * row_h;
            if i == sel_row {
                let r = Rect::from_coords(list_x, ry, list_w, row_h - 4.0);
                rounded.draw_rect(
                    matrix,
                    r,
                    h * 0.010,
                    Color::new(1.0, 1.0, 1.0, 0.06),
                    1.6,
                    Color::new(1.0, 1.0, 1.0, 0.76),
                );
            } else {
                rounded.draw_rect(
                    matrix,
                    Rect::from_coords(list_x, ry + row_h - 5.0, list_w, 1.2),
                    0.0,
                    Color::new(1.0, 1.0, 1.0, 0.10),
                    0.0,
                    no_border,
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

     // Centered label inside Grid/Row toggle pill
    let tgl_label = if state.is_grid() { "Row" } else { "Grid" };
    let tgl_scale = (h * 0.028) / font.line_height;
    batch.px_range = 8.0 * tgl_scale;
    let tgl_w = w * 0.085;
    let tgl_h = h * 0.046;
    let tgl_x = w - pad_x - w * 0.225;
    let tgl_y = top_y - h * 0.004;
    let lbl_w = font.measure_text(tgl_label, tgl_scale);
    draw_text(
        batch,
        font,
        tgl_label,
        tgl_x + (tgl_w - lbl_w) * 0.5,
        tgl_y + (tgl_h - font.line_height * tgl_scale) * 0.5,
        tgl_scale,
        white,
    );

    batch.px_range = 8.0 * nav_scale;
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
        let sel_game = state.get_game_idx();

        if state.is_grid() {
            // --- SPACIOUS 3-COLUMN GRID TEXT ---
            let cols = 3usize;
            let grid_y = h * 0.20;
            let gap_x = w * 0.020;
            let gap_y = h * 0.032;
            let card_w = (w - pad_x * 2.0 - gap_x * 2.0) / 3.0;
            let card_h = h * 0.22;

            let title_s = (h * 0.026) / font.line_height;
            let sub_s = (h * 0.021) / font.line_height;

            for i in 0..=GAMES.len() {
                let col = i % cols;
                let row = i / cols;
                let cx = pad_x + (col as f32) * (card_w + gap_x);
                let cy = grid_y + (row as f32) * (card_h + gap_y);
                let icon_sz = card_h * 0.62;
                let text_x = cx + card_h * 0.19 + icon_sz + w * 0.014;

                if i < GAMES.len() {
                    let g = &GAMES[i];
                    batch.px_range = 8.0 * title_s;
                    draw_text(batch, font, g.title, text_x, cy + card_h * 0.20, title_s, white);

                    batch.px_range = 8.0 * sub_s;
                    draw_text(batch, font, g.system, text_x, cy + card_h * 0.46, sub_s, soft);
                    draw_text(batch, font, g.rom_size, text_x, cy + card_h * 0.63, sub_s, muted);
                    draw_text(batch, font, g.play_time, text_x, cy + card_h * 0.77, sub_s, muted);
                } else {
                    // + ROM Card
                    batch.px_range = 8.0 * title_s;
                    draw_text(batch, font, "Import ROM", text_x, cy + card_h * 0.32, title_s, white);
                    batch.px_range = 8.0 * sub_s;
                    draw_text(
                        batch,
                        font,
                        ".a26  /  .bin  /  .rom",
                        text_x,
                        cy + card_h * 0.58,
                        sub_s,
                        muted,
                    );
                }
            }
        } else {
            // --- PS5 HORIZONTAL ROW TEXT ---
            let game = &GAMES[sel_game];
            let sub_scale = (h * 0.028) / font.line_height;
            batch.px_range = 8.0 * sub_scale;
            draw_text(batch, font, game.title, pad_x, h * 0.345, sub_scale, white);
            let tw = font.measure_text(game.title, sub_scale);
            draw_text(batch, font, "  |  ", pad_x + tw, h * 0.345, sub_scale, muted);
            let pw = font.measure_text("  |  ", sub_scale);
            draw_text(batch, font, game.system, pad_x + tw + pw, h * 0.345, sub_scale, soft);

            // Centered "+ ROM" inside the last rounded tile
            let small_size = h * 0.112;
            let sel_size = h * 0.145;
            let gap = w * 0.015;
            let rom_scale = sub_scale * 0.82;
            batch.px_range = 8.0 * rom_scale;
            let rom_w = font.measure_text("+ ROM", rom_scale);
            let rom_tile_x =
                pad_x + sel_size + small_size * ((GAMES.len() - 1) as f32) + gap * (GAMES.len() as f32);
            let rom_x = rom_tile_x + (small_size - rom_w) * 0.5;
            let rom_y = h * 0.175 + (small_size - font.line_height * rom_scale) * 0.5;
            draw_text(batch, font, "+ ROM", rom_x, rom_y, rom_scale, soft);

            // Hero title
            let title_scale = (h * 0.085) / font.line_height;
            batch.px_range = 8.0 * title_scale;
            draw_text(batch, font, game.title, pad_x, h * 0.635, title_scale, white);

            // Hero subtitle
            let body_scale = (h * 0.028) / font.line_height;
            batch.px_range = 8.0 * body_scale;
            draw_text(batch, font, game.subtitle, pad_x, h * 0.735, body_scale, muted);

            // Play button text
            let play_scale = (h * 0.036) / font.line_height;
            batch.px_range = 8.0 * play_scale;
            let play_w = font.measure_text("Play", play_scale);
            let play_x = pad_x + (w * 0.17 - play_w) * 0.5;
            let play_y = h * 0.80 + (h * 0.074 - font.line_height * play_scale) * 0.5;
            draw_text(batch, font, "Play", play_x, play_y, play_scale, dark);

            // Local stats card text (bottom-right: Play Time + ROM Size)
            let card_x = w - pad_x - w * 0.30 + w * 0.022;
            let card_scale = (h * 0.024) / font.line_height;
            let val_scale = (h * 0.032) / font.line_height;
            batch.px_range = 8.0 * card_scale;
            draw_text(batch, font, "Play Time", card_x, h * 0.79, card_scale, muted);
            draw_text(batch, font, "ROM Size", card_x + w * 0.155, h * 0.79, card_scale, muted);

            batch.px_range = 8.0 * val_scale;
            draw_text(batch, font, game.play_time, card_x, h * 0.83, val_scale, white);
            draw_text(batch, font, game.rom_size, card_x + w * 0.155, h * 0.83, val_scale, white);
        }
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
            "Developers can add photos,",
            pad_x + w * 0.025,
            h * 0.340,
            body_scale * 0.76,
            muted,
        );
        draw_text(
            batch,
            font,
            "system media & save states",
            pad_x + w * 0.025,
            h * 0.378,
            body_scale * 0.76,
            muted,
        );
    } else {
        // --- SETTINGS ---
        let heading_scale = (h * 0.052) / font.line_height;
        let row_scale = (h * 0.032) / font.line_height;
        let list_x = pad_x + w * 0.04 + w * 0.022;
        let list_right = pad_x + w * 0.04 + w * 0.56 - w * 0.022;
        let start_y = h * 0.26;
        let row_h = h * 0.095;
        let sel_row = state.get_setting_idx();

        batch.px_range = 8.0 * heading_scale;
        draw_text(batch, font, "Settings", pad_x + w * 0.04, h * 0.16, heading_scale, white);

        let labels = ["Theme", "Wave Intensity", "Particles", "FPS Overlay", "System"];
        let values = [
            if state.is_oled() { "OLED Black" } else { "Frost Gray" },
            state.wave_label(),
            state.particle_label(),
            if state.fps_overlay() { "ON" } else { "OFF" },
            "no_std",
        ];

        batch.px_range = 8.0 * row_scale;
        for i in 0..5 {
            let ry = start_y + (i as f32) * row_h + (row_h - font.line_height * row_scale) * 0.42;
            let c = if i == sel_row { white } else { soft };
            draw_text(batch, font, labels[i], list_x, ry, row_scale, c);

            let vw = font.measure_text(values[i], row_scale);
            draw_text(
                batch,
                font,
                values[i],
                list_right - vw,
                ry,
                row_scale,
                if i == sel_row { white } else { muted },
            );
        }

        // --- CREDITS (Right column of Settings) ---
        let cred_x = pad_x + w * 0.635;
        let cred_title_s = (h * 0.036) / font.line_height;
        let cred_lbl_s = (h * 0.020) / font.line_height;
        let cred_name_s = (h * 0.024) / font.line_height;

        draw_text(batch, font, "Credits", cred_x, start_y, cred_title_s, white);

        draw_text(batch, font, "Creator", cred_x, start_y + h * 0.09, cred_lbl_s, muted);
        draw_text(batch, font, "versonr7", cred_x, start_y + h * 0.128, cred_name_s, white);

        draw_text(batch, font, "AI Engineering", cred_x, start_y + h * 0.21, cred_lbl_s, muted);
        draw_text(
            batch,
            font,
            "Gemini helium & hydrogen",
            cred_x,
            start_y + h * 0.248,
            cred_name_s,
            soft,
        );

        draw_text(batch, font, "Contributors", cred_x, start_y + h * 0.33, cred_lbl_s, muted);
        draw_text(batch, font, "Open for PRs", cred_x, start_y + h * 0.368, cred_name_s, muted);
    }
}
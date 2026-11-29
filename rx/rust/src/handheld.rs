//! 3DS-style HOME: a hero top screen and a software-grid bottom screen.
//!
//! The cards layout is untouched — this module only draws when the saved home
//! style is `Mode::ThreeDs`. Both screens stay in the same 1920x1080 design
//! space and reuse the launcher palette, type and icon system (box art, else
//! the package icon, else the procedural seed gradient), so media picked in
//! Settings appears on the tiles unchanged.

use crate::model::{AppEntry, State};
use crate::scene::{rect, Cmd, Fill, Gradient, ImgId};
use crate::text::{self, Align, Weight};
use crate::theme::{white, Palette};
use crate::ui::{self, glyph_at, label, pill, Glyph, Ctx};
use tiny_skia::Color;

// The two screens, in design space. The top screen is the wide hero panel, the
// bottom screen the (narrower, taller) software grid.
pub const PAD: f32 = 120.0;
pub const SCREEN_W: f32 = 1680.0;
pub const TOP_Y: f32 = 56.0;
pub const TOP_H: f32 = 452.0;
pub const BOT_Y: f32 = 548.0;
pub const BOT_H: f32 = 472.0;
pub const RADIUS: f32 = 30.0;

pub const GRID_COLS: usize = 9;
pub const GRID_ROWS: usize = 2;
pub const PAGE_SIZE: usize = GRID_COLS * GRID_ROWS;

pub const ADD_COLS: usize = 2;
pub const ADD_ROWS: usize = 5;
pub const ADD_PAGE_SIZE: usize = ADD_COLS * ADD_ROWS;

const TILE: f32 = 128.0;
const PITCH_X: f32 = 170.0;
const PITCH_Y: f32 = 162.0;
const GRID_TOP: f32 = 614.0;

// ---------------------------------------------------------------- geometry
// Drawing and hit testing share these, so a tap always lands on what is drawn.

/// One grid cell: the icon square plus the label line under it.
pub fn tile_rect(cell: usize) -> (f32, f32, f32, f32) {
    let col = cell % GRID_COLS;
    let row = (cell / GRID_COLS).min(GRID_ROWS - 1);
    let total = (GRID_COLS - 1) as f32 * PITCH_X + TILE;
    (
        (1920.0 - total) * 0.5 + col as f32 * PITCH_X,
        GRID_TOP + row as f32 * PITCH_Y,
        TILE,
        TILE + 30.0,
    )
}

pub fn prev_page_rect() -> (f32, f32, f32, f32) {
    (1648.0, 566.0, 44.0, 44.0)
}

pub fn next_page_rect() -> (f32, f32, f32, f32) {
    (1708.0, 566.0, 44.0, 44.0)
}

pub fn add_button_rect() -> (f32, f32, f32, f32) {
    (1516.0, 956.0, 260.0, 56.0)
}

pub fn power_rect() -> (f32, f32, f32, f32) {
    (1346.0, 86.0, 56.0, 56.0)
}

pub fn gear_rect() -> (f32, f32, f32, f32) {
    (1410.0, 86.0, 56.0, 56.0)
}

/// The pill on the top screen that opens the game (widget) page.
pub fn open_pill_rect() -> (f32, f32, f32, f32) {
    (1444.0, 394.0, 320.0, 78.0)
}

/// Back to the grid from the game page, on the bottom screen.
pub fn home_chip_rect() -> (f32, f32, f32, f32) {
    (144.0, 560.0, 150.0, 48.0)
}

/// The game preview widget, which is also the Play target.
pub fn preview_rect() -> (f32, f32, f32, f32) {
    (144.0, 722.0, 1632.0, 282.0)
}

pub fn add_done_rect() -> (f32, f32, f32, f32) {
    (1600.0, 566.0, 156.0, 48.0)
}

pub fn add_prev_rect() -> (f32, f32, f32, f32) {
    (1414.0, 566.0, 44.0, 44.0)
}

pub fn add_next_rect() -> (f32, f32, f32, f32) {
    (1474.0, 566.0, 44.0, 44.0)
}

pub fn add_row_rect(slot: usize) -> (f32, f32, f32, f32) {
    const CELL_W: f32 = 808.0;
    const CELL_H: f32 = 60.0;
    let col = slot % ADD_COLS;
    let row = (slot / ADD_COLS).min(ADD_ROWS - 1);
    (
        144.0 + col as f32 * (CELL_W + 16.0),
        646.0 + row as f32 * 68.0,
        CELL_W,
        CELL_H,
    )
}

// ------------------------------------------------------------------ drawing

/// The whole handheld home: ambient artwork behind two stacked screens.
pub fn build(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    ambient(out, ctx, state);
    screens(out, ctx, state);
}

fn ambient(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    let full = rect(0.0, 0.0, ctx.w, ctx.h);
    match state.selected_app() {
        Some(app) => {
            let art = if app.hero != ImgId::None {
                app.hero
            } else {
                app.boxart
            };
            if art != ImgId::None {
                out.push(Cmd::Image {
                    rect: full,
                    radius: 0.0,
                    img: art,
                    uv: rect(0.0, 0.0, 1.0, 1.0),
                    alpha: 0.62,
                    tint: Some(Color::from_rgba8(10, 14, 30, 120)),
                });
            } else {
                ui::card_placeholder(out, ctx, full, 0.0, app.seed);
            }
        }
        None => {
            out.push(Cmd::RoundRect {
                rect: full,
                radius: 0.0,
                fill: Some(Fill::Vertical(Gradient {
                    top: Color::from_rgba8(16, 18, 30, 255),
                    bottom: Color::from_rgba8(6, 8, 14, 255),
                })),
                stroke: None,
            });
        }
    }
}

/// Everything that is not the ambient artwork (cached as the chrome layer).
pub fn screens(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    // A full-bleed scrim so the ambient art settles behind the two screens.
    out.push(Cmd::RoundRect {
        rect: rect(0.0, 0.0, ctx.w, ctx.h),
        radius: 0.0,
        fill: Some(Fill::Solid(Color::from_rgba8(5, 7, 14, 190))),
        stroke: None,
    });
    top_screen(out, ctx, state);
    bottom_screen(out, ctx, state);
}

fn top_screen(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    // A soft drop shadow, the only place either screen breaks the flat look.
    out.push(Cmd::RoundRect {
        rect: ctx.r(PAD - 6.0, TOP_Y - 2.0, SCREEN_W + 12.0, TOP_H + 16.0),
        radius: ctx.d(RADIUS + 8.0),
        fill: Some(Fill::Solid(Color::from_rgba8(0, 0, 0, 120))),
        stroke: None,
    });
    let screen = ctx.r(PAD, TOP_Y, SCREEN_W, TOP_H);
    let Some(app) = state.selected_app() else {
        out.push(Cmd::RoundRect {
            rect: screen,
            radius: ctx.d(RADIUS),
            fill: Some(Fill::Solid(Color::from_rgba8(14, 16, 26, 255))),
            stroke: Some((1.4 * ctx.s, white(40))),
        });
        label(
            out,
            ctx,
            "No games yet",
            PAD + SCREEN_W * 0.5,
            TOP_Y + TOP_H * 0.5,
            40.0,
            white(150),
            Weight::Medium,
            Align::Center,
        );
        return;
    };

    // The hero itself, cropped into the top screen.
    let art = if app.hero != ImgId::None {
        app.hero
    } else {
        app.boxart
    };
    if art != ImgId::None {
        out.push(Cmd::Image {
            rect: screen,
            radius: ctx.d(RADIUS),
            img: art,
            uv: rect(0.0, 0.0, 1.0, 1.0),
            alpha: 1.0,
            tint: Some(Color::from_rgba8(10, 14, 30, 36)),
        });
    } else {
        ui::card_placeholder(out, ctx, screen, ctx.d(RADIUS), app.seed);
    }

    // Legibility: dark under the name, a thin top wash for the status chip.
    out.push(Cmd::RoundRect {
        rect: ctx.r(PAD, TOP_Y + TOP_H * 0.38, SCREEN_W, TOP_H * 0.62),
        radius: 0.0,
        fill: Some(Fill::Vertical(Gradient {
            top: Color::from_rgba8(4, 6, 14, 0),
            bottom: Color::from_rgba8(4, 6, 14, 216),
        })),
        stroke: None,
    });
    out.push(Cmd::RoundRect {
        rect: screen,
        radius: ctx.d(RADIUS),
        fill: None,
        stroke: Some((1.6 * ctx.s, white(46))),
    });

    status_chip(out, ctx, state);

    // Accent rule, game name and metadata.
    let left = PAD + 40.0;
    out.push(Cmd::RoundRect {
        rect: ctx.r(left, TOP_Y + TOP_H - 152.0, 56.0, 6.0),
        radius: ctx.d(3.0),
        fill: Some(Fill::Solid(Palette::ACCENT())),
        stroke: None,
    });
    let name_w = if state.game_open {
        SCREEN_W - 80.0
    } else {
        open_pill_rect().0 - left - 32.0
    };
    let name = text::ellipsize(&app.label, ctx.d(name_w), ctx.d(58.0), Weight::Medium);
    label(
        out,
        ctx,
        &name,
        left,
        TOP_Y + TOP_H - 96.0,
        58.0,
        white(250),
        Weight::Medium,
        Align::Left,
    );

    let played = crate::home::format_play_time(app.play_ms);
    let last = if app.last_played_min == 0 {
        "Never played".to_string()
    } else if app.last_played_min < 60 {
        format!("{}m ago", app.last_played_min)
    } else if app.last_played_min < 1440 {
        format!("{}h ago", app.last_played_min / 60)
    } else {
        format!("{}d ago", app.last_played_min / 1440)
    };
    let meta = format!("{played} played   ·   {last}   ·   v{}", app.version);
    label(
        out,
        ctx,
        &meta,
        left,
        TOP_Y + TOP_H - 52.0,
        26.0,
        white(196),
        Weight::Regular,
        Align::Left,
    );

    if !state.game_open {
        let (x, y, w, h) = open_pill_rect();
        pill(
            out,
            ctx,
            ctx.r(x, y, w, h),
            ctx.d(h * 0.5),
            Fill::Solid(white(242)),
            "Open game",
            30.0,
            Color::from_rgba8(18, 14, 28, 255),
            Weight::Medium,
            Some(Glyph::Play),
            Color::from_rgba8(18, 14, 28, 255),
        );
    }
}

/// Clock on the left, PULSE + settings + battery in a glass chip on the right.
fn status_chip(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    label(
        out,
        ctx,
        &state.status.clock,
        PAD + 40.0,
        TOP_Y + 62.0,
        32.0,
        white(240),
        Weight::Medium,
        Align::Left,
    );

    let chip = ctx.r(1334.0, 78.0, 430.0, 72.0);
    ui::glass(out, ctx, chip, ctx.d(36.0), 1.0);
    ui::circle_button(out, ctx, 1374.0, 114.0, 56.0, Glyph::Power, state.pulse.visible());
    ui::circle_button(out, ctx, 1438.0, 114.0, 56.0, Glyph::Gear, false);

    // Battery, drawn the same way the cards top bar does.
    let bx = 1478.0;
    let by = 103.0;
    out.push(Cmd::RoundRect {
        rect: ctx.r(bx, by, 46.0, 22.0),
        radius: ctx.d(6.0),
        fill: None,
        stroke: Some((2.0 * ctx.s, white(200))),
    });
    let level = (state.status.battery.min(100) as f32) / 100.0;
    let bar_color = if state.status.battery <= 15 {
        Palette::DANGER()
    } else if state.status.battery <= 30 {
        Palette::WARN()
    } else {
        Palette::GOOD()
    };
    out.push(Cmd::RoundRect {
        rect: ctx.r(bx + 4.0, by + 4.0, 38.0 * level, 14.0),
        radius: ctx.d(4.0),
        fill: Some(Fill::Solid(bar_color)),
        stroke: None,
    });
    label(
        out,
        ctx,
        &format!("{}%", state.status.battery),
        1740.0,
        TOP_Y + 62.0,
        26.0,
        white(232),
        Weight::Medium,
        Align::Right,
    );
}

fn bottom_screen(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    out.push(Cmd::RoundRect {
        rect: ctx.r(PAD - 6.0, BOT_Y - 2.0, SCREEN_W + 12.0, BOT_H + 14.0),
        radius: ctx.d(RADIUS + 8.0),
        fill: Some(Fill::Solid(Color::from_rgba8(0, 0, 0, 120))),
        stroke: None,
    });
    let panel = ctx.r(PAD, BOT_Y, SCREEN_W, BOT_H);
    out.push(Cmd::RoundRect {
        rect: panel,
        radius: ctx.d(RADIUS),
        fill: Some(Fill::Vertical(Gradient {
            top: Color::from_rgba8(23, 25, 40, 250),
            bottom: Color::from_rgba8(11, 12, 21, 252),
        })),
        stroke: Some((1.4 * ctx.s, white(40))),
    });
    if state.game_open {
        game_widgets(out, ctx, state);
    } else {
        grid(out, ctx, state);
    }
}

fn grid(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    let indices = state.grid_apps();
    let pages = state.grid_page_count();
    let page = state.grid_page.min(pages - 1);

    label(
        out,
        ctx,
        "SOFTWARE",
        PAD + 24.0,
        BOT_Y + 48.0,
        24.0,
        white(150),
        Weight::Medium,
        Align::Left,
    );
    let count = if indices.len() == 1 {
        "1 game".to_string()
    } else {
        format!("{} games", indices.len())
    };
    label(
        out,
        ctx,
        &count,
        PAD + 172.0,
        BOT_Y + 48.0,
        22.0,
        white(105),
        Weight::Regular,
        Align::Left,
    );

    // Paging: dots plus real chevron buttons.
    if pages > 1 {
        ui::dots(out, ctx, 1560.0, BOT_Y + 40.0, pages.min(6), page.min(5));
    }
    if page > 0 {
        ui::circle_button(out, ctx, 1670.0, BOT_Y + 40.0, 44.0, Glyph::ChevronLeft, false);
    }
    if page + 1 < pages {
        ui::circle_button(out, ctx, 1730.0, BOT_Y + 40.0, 44.0, Glyph::ChevronRight, false);
    }

    if indices.is_empty() {
        label(
            out,
            ctx,
            "Nothing on the bottom screen yet. Tap Add games to choose what lives here.",
            PAD + SCREEN_W * 0.5,
            BOT_Y + 250.0,
            26.0,
            white(150),
            Weight::Regular,
            Align::Center,
        );
    }

    for cell in 0..PAGE_SIZE {
        let Some(index) = indices.get(page * PAGE_SIZE + cell).copied() else {
            break;
        };
        let (x, y, _, _) = tile_rect(cell);
        tile(out, ctx, &state.apps[index], x, y, index == state.selected);
    }

    label(
        out,
        ctx,
        "Tap a game to focus it, then tap it again to open it.",
        PAD + 24.0,
        BOT_Y + BOT_H - 34.0,
        20.0,
        white(112),
        Weight::Regular,
        Align::Left,
    );
    let (ax, ay, aw, ah) = add_button_rect();
    pill(
        out,
        ctx,
        ctx.r(ax, ay, aw, ah),
        ctx.d(ah * 0.5),
        Fill::Solid(white(28)),
        "Add games",
        22.0,
        white(232),
        Weight::Medium,
        Some(Glyph::Plus),
        white(232),
    );
    out.push(Cmd::RoundRect {
        rect: ctx.r(ax, ay, aw, ah),
        radius: ctx.d(ah * 0.5),
        fill: None,
        stroke: Some((1.2 * ctx.s, white(48))),
    });
}

/// One software tile: artwork in the shared icon system, name beneath.
fn tile(out: &mut Vec<Cmd>, ctx: &Ctx, app: &AppEntry, x: f32, y: f32, selected: bool) {
    let icon = ctx.r(x, y, TILE, TILE);
    out.push(Cmd::RoundRect {
        rect: icon,
        radius: ctx.d(24.0),
        fill: Some(Fill::Solid(Color::from_rgba8(255, 255, 255, 18))),
        stroke: Some((1.2 * ctx.s, white(30))),
    });
    let art = if app.boxart != ImgId::None {
        app.boxart
    } else {
        app.icon
    };
    if art != ImgId::None {
        out.push(Cmd::Image {
            rect: icon,
            radius: ctx.d(24.0),
            img: art,
            uv: rect(0.0, 0.0, 1.0, 1.0),
            alpha: 1.0,
            tint: Some(Color::from_rgba8(10, 14, 30, 18)),
        });
    } else {
        ui::card_placeholder(out, ctx, icon, ctx.d(24.0), app.seed);
        glyph_at(out, ctx, Glyph::Grid, x + TILE * 0.5, y + TILE * 0.5, 34.0, white(220));
    }

    if selected {
        out.push(Cmd::RoundRect {
            rect: ctx.r(x - 4.0, y - 4.0, TILE + 8.0, TILE + 8.0),
            radius: ctx.d(28.0),
            fill: None,
            stroke: Some((3.0 * ctx.s, Palette::ACCENT())),
        });
        out.push(Cmd::RoundRect {
            rect: ctx.r(x - 11.0, y - 11.0, TILE + 22.0, TILE + 22.0),
            radius: ctx.d(35.0),
            fill: None,
            stroke: Some((1.2 * ctx.s, Color::from_rgba8(0xB4, 0x5C, 0xFF, 64))),
        });
    }

    let label_text = text::ellipsize(&app.label, ctx.d(TILE + 12.0), ctx.d(22.0), Weight::Medium);
    label(
        out,
        ctx,
        &label_text,
        x + TILE * 0.5,
        y + TILE + 26.0,
        22.0,
        if selected { white(250) } else { white(184) },
        Weight::Medium,
        Align::Center,
    );
}

/// The widget menu, on the bottom screen. Only reachable while a game is open.
fn game_widgets(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    let (hx, hy, hw, hh) = home_chip_rect();
    out.push(Cmd::RoundRect {
        rect: ctx.r(hx, hy, hw, hh),
        radius: ctx.d(hh * 0.5),
        fill: Some(Fill::Solid(white(28))),
        stroke: Some((1.2 * ctx.s, white(46))),
    });
    glyph_at(out, ctx, Glyph::Home, hx + 28.0, hy + hh * 0.5, 26.0, white(236));
    label(
        out,
        ctx,
        "HOME",
        hx + 52.0,
        hy + hh * 0.5 + 8.0,
        20.0,
        white(236),
        Weight::Medium,
        Align::Left,
    );

    if let Some(app) = state.selected_app() {
        let name = text::ellipsize(&app.label, ctx.d(1180.0), ctx.d(26.0), Weight::Medium);
        label(
            out,
            ctx,
            &name,
            hx + hw + 24.0,
            hy + hh * 0.5 + 9.0,
            26.0,
            white(215),
            Weight::Medium,
            Align::Left,
        );
    }

    let gap = 16.0;
    let card_w = (1632.0 - gap * 2.0) / 3.0;
    activity_card(out, ctx, ctx.r(144.0, 626.0, card_w, 80.0), state);
    storage_card(out, ctx, ctx.r(144.0 + card_w + gap, 626.0, card_w, 80.0), state);
    online_card(out, ctx, ctx.r(144.0 + (card_w + gap) * 2.0, 626.0, card_w, 80.0), state);

    let (px, py, pw, ph) = preview_rect();
    preview(out, ctx, ctx.r(px, py, pw, ph), state);
}

fn widget_card(out: &mut Vec<Cmd>, ctx: &Ctx, r: crate::scene::Rect, title: &str, value: &str) {
    ui::glass(out, ctx, r, ctx.d(22.0), 1.0);
    label(
        out,
        ctx,
        title,
        (r.left() - ctx.ox) / ctx.s + 24.0,
        (r.top() - ctx.oy) / ctx.s + 34.0,
        21.0,
        white(150),
        Weight::Regular,
        Align::Left,
    );
    label(
        out,
        ctx,
        value,
        (r.left() - ctx.ox) / ctx.s + 24.0,
        (r.top() - ctx.oy) / ctx.s + 66.0,
        28.0,
        white(244),
        Weight::Medium,
        Align::Left,
    );
}

fn activity_card(out: &mut Vec<Cmd>, ctx: &Ctx, r: crate::scene::Rect, state: &State) {
    let played = state.apps.iter().map(|a| a.play_ms).max().unwrap_or(0);
    widget_card(
        out,
        ctx,
        r,
        "Play Activity",
        &crate::home::format_play_time(played),
    );
    let bars = [0.35f32, 0.55, 0.42, 0.78, 0.62, 0.9, 0.48];
    let bar_w = 14.0;
    let gap = 8.0;
    let right = (r.right() - ctx.ox) / ctx.s;
    let top = (r.top() - ctx.oy) / ctx.s;
    let mut x = right - 24.0 - (bar_w + gap) * bars.len() as f32;
    for (i, v) in bars.iter().enumerate() {
        let h = 34.0 * v;
        out.push(Cmd::RoundRect {
            rect: ctx.r(x, top + 62.0 - h, bar_w, h),
            radius: ctx.d(4.0),
            fill: Some(Fill::Solid(if i == 6 { white(235) } else { white(90) })),
            stroke: None,
        });
        x += bar_w + gap;
    }
}

fn storage_card(out: &mut Vec<Cmd>, ctx: &Ctx, r: crate::scene::Rect, state: &State) {
    let free = crate::home::format_bytes(state.status.free_bytes);
    widget_card(out, ctx, r, "Storage", if free.is_empty() { "—" } else { &free });
    let left = (r.left() - ctx.ox) / ctx.s + 24.0;
    let top = (r.top() - ctx.oy) / ctx.s + 68.0;
    let width = (r.width() / ctx.s) - 48.0;
    out.push(Cmd::RoundRect {
        rect: ctx.r(left, top, width, 8.0),
        radius: ctx.d(4.0),
        fill: Some(Fill::Solid(white(30))),
        stroke: None,
    });
    out.push(Cmd::RoundRect {
        rect: ctx.r(left, top, width * 0.62, 8.0),
        radius: ctx.d(4.0),
        fill: Some(Fill::Solid(white(190))),
        stroke: None,
    });
}

fn online_card(out: &mut Vec<Cmd>, ctx: &Ctx, r: crate::scene::Rect, state: &State) {
    widget_card(
        out,
        ctx,
        r,
        "Online",
        if state.status.online { "Wi-Fi · 4 friends" } else { "Offline" },
    );
    let right = (r.right() - ctx.ox) / ctx.s - 40.0;
    let top = (r.top() - ctx.oy) / ctx.s + 30.0;
    glyph_at(
        out,
        ctx,
        Glyph::Wifi,
        right,
        top,
        30.0,
        if state.status.online { white(235) } else { white(110) },
    );
}

fn preview(out: &mut Vec<Cmd>, ctx: &Ctx, r: crate::scene::Rect, state: &State) {
    let Some(app) = state.selected_app() else { return };
    let radius = ctx.d(24.0);
    let art = if app.hero != ImgId::None {
        app.hero
    } else {
        app.boxart
    };
    if art != ImgId::None {
        out.push(Cmd::Image {
            rect: r,
            radius,
            img: art,
            uv: rect(0.0, 0.0, 1.0, 1.0),
            alpha: 1.0,
            tint: Some(Color::from_rgba8(8, 10, 20, 40)),
        });
    } else {
        ui::card_placeholder(out, ctx, r, radius, app.seed);
    }
    out.push(Cmd::RoundRect {
        rect: rect(r.left(), r.top() + r.height() * 0.42, r.width(), r.height() * 0.58),
        radius: 0.0,
        fill: Some(Fill::Vertical(Gradient {
            top: Color::from_rgba8(0, 0, 0, 0),
            bottom: Color::from_rgba8(0, 0, 0, 200),
        })),
        stroke: None,
    });
    out.push(Cmd::RoundRect {
        rect: r,
        radius,
        fill: None,
        stroke: Some((1.4 * ctx.s, white(44))),
    });

    let left = (r.left() - ctx.ox) / ctx.s + 32.0;
    let bottom = (r.bottom() - ctx.oy) / ctx.s;
    let name = text::ellipsize(&app.label, ctx.d(900.0), ctx.d(42.0), Weight::Medium);
    label(out, ctx, &name, left, bottom - 66.0, 42.0, white(248), Weight::Medium, Align::Left);
    label(
        out,
        ctx,
        "Play on this screen, or press Back to return to the grid.",
        left,
        bottom - 28.0,
        21.0,
        white(180),
        Weight::Regular,
        Align::Left,
    );

    let play = ctx.r(1464.0, 890.0, 280.0, 72.0);
    pill(
        out,
        ctx,
        play,
        play.height() * 0.5,
        Fill::Solid(white(242)),
        "Play",
        30.0,
        Color::from_rgba8(18, 14, 28, 255),
        Weight::Medium,
        Some(Glyph::Play),
        Color::from_rgba8(18, 14, 28, 255),
    );
}

/// The "add games" sheet, drawn over the bottom screen while it is open.
pub fn add_games(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    out.push(Cmd::RoundRect {
        rect: ctx.r(PAD - 6.0, BOT_Y - 2.0, SCREEN_W + 12.0, BOT_H + 14.0),
        radius: ctx.d(RADIUS + 8.0),
        fill: Some(Fill::Solid(Color::from_rgba8(0, 0, 0, 150))),
        stroke: None,
    });
    out.push(Cmd::RoundRect {
        rect: ctx.r(PAD, BOT_Y, SCREEN_W, BOT_H),
        radius: ctx.d(RADIUS),
        fill: Some(Fill::Solid(Color::from_rgba8(12, 13, 22, 253))),
        stroke: Some((1.4 * ctx.s, white(44))),
    });

    label(
        out,
        ctx,
        "Add games",
        PAD + 24.0,
        BOT_Y + 52.0,
        32.0,
        white(244),
        Weight::Medium,
        Align::Left,
    );
    label(
        out,
        ctx,
        "Tap a game to add or remove it from the bottom screen.",
        PAD + 24.0,
        BOT_Y + 82.0,
        20.0,
        white(130),
        Weight::Regular,
        Align::Left,
    );

    let pages = state.add_page_count();
    let page = state.add_page.min(pages - 1);
    if pages > 1 {
        label(
            out,
            ctx,
            &format!("{} / {}", page + 1, pages),
            1396.0,
            BOT_Y + 56.0,
            22.0,
            white(170),
            Weight::Regular,
            Align::Right,
        );
        if page > 0 {
            ui::circle_button(out, ctx, 1436.0, BOT_Y + 44.0, 44.0, Glyph::ChevronLeft, false);
        }
        if page + 1 < pages {
            ui::circle_button(out, ctx, 1496.0, BOT_Y + 44.0, 44.0, Glyph::ChevronRight, false);
        }
    }
    let (dx, dy, dw, dh) = add_done_rect();
    pill(
        out,
        ctx,
        ctx.r(dx, dy, dw, dh),
        ctx.d(dh * 0.5),
        Fill::Solid(white(238)),
        "Done",
        22.0,
        Color::from_rgba8(18, 14, 28, 255),
        Weight::Medium,
        None,
        white(0),
    );

    for slot in 0..ADD_PAGE_SIZE {
        let Some(index) = state.add_order().get(page * ADD_PAGE_SIZE + slot).copied() else {
            break;
        };
        let app = &state.apps[index];
        let (x, y, w, h) = add_row_rect(slot);
        let pinned = state.is_pinned(&app.package);
        out.push(Cmd::RoundRect {
            rect: ctx.r(x, y, w, h),
            radius: ctx.d(16.0),
            fill: Some(Fill::Solid(if pinned {
                Color::from_rgba8(0xB4, 0x5C, 0xFF, 44)
            } else {
                white(16)
            })),
            stroke: Some((1.0 * ctx.s, white(if pinned { 54 } else { 30 }))),
        });

        let icon = ctx.r(x + 10.0, y + 8.0, 44.0, 44.0);
        let art = if app.boxart != ImgId::None {
            app.boxart
        } else {
            app.icon
        };
        if art != ImgId::None {
            out.push(Cmd::Image {
                rect: icon,
                radius: ctx.d(10.0),
                img: art,
                uv: rect(0.0, 0.0, 1.0, 1.0),
                alpha: 1.0,
                tint: None,
            });
        } else {
            ui::card_placeholder(out, ctx, icon, ctx.d(10.0), app.seed);
        }
        let name = text::ellipsize(&app.label, ctx.d(w - 150.0), ctx.d(23.0), Weight::Medium);
        label(
            out,
            ctx,
            &name,
            x + 68.0,
            y + h * 0.5 + 8.0,
            23.0,
            white(if pinned { 246 } else { 200 }),
            Weight::Medium,
            Align::Left,
        );

        let cx = x + w - 30.0;
        let cy = y + h * 0.5;
        out.push(Cmd::Circle {
            cx: ctx.x(cx),
            cy: ctx.y(cy),
            radius: ctx.d(13.0),
            fill: Some(Fill::Solid(if pinned {
                Palette::ACCENT()
            } else {
                white(0)
            })),
            stroke: Some((1.6 * ctx.s, white(if pinned { 200 } else { 80 }))),
        });
        if pinned {
            glyph_at(out, ctx, Glyph::Check, cx, cy, 18.0, white(255));
        }
    }
}

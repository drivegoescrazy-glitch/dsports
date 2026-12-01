//! ES-DE mode — a port of Art Book Next (ES-DE Edition) for the top screen.
//!
//! The theme has two views and so does this: a **system menu** whose systems
//! carry their own games, and a **gamelist** whose entries run down the right
//! hand column and fade into the selected game's picture. The picture is either
//! the game's own artwork or its box art, chosen per system and remembered.
//!
//! Only the top screen is replaced: the bottom screen keeps the widget stack
//! (or the compact PULSE tuner) exactly as the CardsNX layout draws it.
//!
//! Colours, faces and the list/gamelist geometry come from the theme's own
//! `colors.xml` and `aspect-ratio-16-9.xml` layout, mirrored so the list sits on
//! the right.

use crate::model::{ArtMode, State};
use crate::scene::{rect, Cmd, Fill, Gradient, ImgId, Rect};
use crate::text::{self, Align, Family, Weight};
use crate::theme::esde as p;
use crate::ui::{glyph_at, Ctx, Glyph};
use tiny_skia::Color;

const DESIGN_W: f32 = 1920.0;

/// What the pointer landed on. Geometry lives here so the painter and the hit
/// test can never disagree.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hit {
    None,
    /// Settings, top-right.
    Gear,
    /// PULSE, top-right.
    Power,
    /// The picture / box art switch in the gamelist header.
    ArtChip,
    /// A system in the system menu.
    System(usize),
    /// A game row in the gamelist.
    Row(usize),
}

// --------------------------------------------------------------------- layout

/// A system's slot in the carousel: (system index, left, width, baseline).
fn carousel(state: &State) -> Vec<(usize, f32, f32, f32)> {
    let systems: Vec<String> = state
        .esde_systems()
        .into_iter()
        .map(|(page, _)| page.title().to_string())
        .collect();
    if systems.is_empty() {
        return Vec::new();
    }
    let gap = 58.0;
    let widths: Vec<f32> = systems
        .iter()
        .enumerate()
        .map(|(i, title)| {
            if i == state.esde_system {
                text::measure_in(title, 46.0, Weight::Medium, Family::Changa)
            } else {
                text::measure_in(title, 27.0, Weight::Medium, Family::MulishLight)
            }
        })
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + gap * (widths.len().saturating_sub(1)) as f32;
    let mut x = (DESIGN_W - total) * 0.5;
    let mut out = Vec::with_capacity(systems.len());
    for (i, width) in widths.into_iter().enumerate() {
        let baseline = if i == state.esde_system { 400.0 } else { 393.0 };
        out.push((i, x, width, baseline));
        x += width + gap;
    }
    out
}

/// Vertical layout of the gamelist: (first row, list x, row width).
fn list_geometry() -> (f32, f32, f32) {
    (DESIGN_W - p::LIST_W, p::LIST_W - 2.0 * p::MARGIN, p::LIST_W)
}

fn row_rect(slot: usize) -> Rect {
    let (x, _w, _lw) = list_geometry();
    rect(
        x + p::MARGIN - 16.0,
        p::ROW_TOP + p::ROW_H * slot as f32 - 3.0,
        p::LIST_W - 2.0 * p::MARGIN + 32.0,
        p::ROW_H - 8.0,
    )
}

/// The composition the top screen uses right now. The system menu always lays
/// the artwork across the strip — the theme's system view is artwork behind the
/// wordmark — while the gamelist honours the system's picture / box art choice.
pub fn art_mode(state: &State) -> ArtMode {
    if state.esde_open {
        state.esde_art_mode()
    } else {
        ArtMode::Picture
    }
}

/// The game artwork a system shows: the games' own picture, or their box art.
fn art_for(state: &State, app: &crate::model::AppEntry) -> ImgId {
    let mode = art_mode(state);
    let preferred = match mode {
        ArtMode::Picture => app.hero,
        ArtMode::BoxArt => app.boxart,
    };
    if preferred != ImgId::None {
        return preferred;
    }
    // Never show an empty page: fall back to whatever art the app does have.
    for candidate in [app.boxart, app.hero, app.icon] {
        if candidate != ImgId::None {
            return candidate;
        }
    }
    ImgId::None
}

/// Artwork of the game the top screen is currently about.
pub fn focused_art(state: &State) -> (ImgId, u32) {
    match state.selected_app() {
        Some(app) => (art_for(state, app), app.seed),
        None => (ImgId::None, 0),
    }
}

// -------------------------------------------------------------------- drawing

/// The backdrop layer: the focused game's artwork across the top screen.
///
/// A screenshot fills the strip; a box art cover keeps its own portrait shape
/// (stretching a cover across a 32:9 strip would be the one thing no theme
/// does), with a dimmed echo of it behind so the page does not go flat.
pub fn backdrop(out: &mut Vec<Cmd>, ctx: &Ctx, art: ImgId, seed: u32, mode: ArtMode) {
    let full = ctx.r(0.0, 0.0, DESIGN_W, p::HEIGHT);
    if art == ImgId::None {
        crate::ui::card_placeholder(out, ctx, full, 0.0, seed);
        return;
    }
    match mode {
        ArtMode::Picture => out.push(Cmd::Image {
            rect: full,
            radius: 0.0,
            img: art,
            uv: rect(0.0, 0.0, 1.0, 1.0),
            alpha: 1.0,
            tint: Some(Color::from_rgba8(8, 10, 16, 30)),
        }),
        ArtMode::BoxArt => {
            out.push(Cmd::Image {
                rect: full,
                radius: 0.0,
                img: art,
                uv: rect(0.0, 0.0, 1.0, 1.0),
                alpha: 0.55,
                tint: Some(Color::from_rgba8(6, 8, 14, 150)),
            });
            // A 3:4 cover, standing on the page like the theme's boxart variant.
            // It clears the clock above and the help bar below.
            let height = p::HEIGHT - 160.0;
            let width = height * 0.7;
            let cover = ctx.r(
                p::MARGIN + 32.0,
                (p::HEIGHT - height) * 0.5,
                width,
                height,
            );
            out.push(Cmd::RoundRect {
                rect: cover,
                radius: ctx.d(4.0),
                fill: Some(Fill::Solid(Color::from_rgba8(0, 0, 0, 160))),
                stroke: None,
            });
            out.push(Cmd::Image {
                rect: cover,
                radius: ctx.d(4.0),
                img: art,
                uv: rect(0.0, 0.0, 1.0, 1.0),
                alpha: 1.0,
                tint: None,
            });
            out.push(Cmd::RoundRect {
                rect: cover,
                radius: ctx.d(4.0),
                fill: None,
                stroke: Some((1.0 * ctx.s, white(0x26))),
            });
        }
    }
}

/// The whole ES-DE screen in one command list (preview and CPU raster path).
pub fn build(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    let (art, seed) = focused_art(state);
    backdrop(out, ctx, art, seed, art_mode(state));
    chrome(out, ctx, state);
}

/// The static part: whichever view is open, its header and the help bar.
pub fn chrome(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    if state.esde_open {
        gamelist(out, ctx, state);
    } else {
        systems(out, ctx, state);
    }
    header(out, ctx, state);
    help(out, ctx, state);
    // The bottom screen is untouched by ES-DE mode: the same widget stack, or
    // the compact PULSE tuner while that is switched on.
    if state.split() {
        crate::dual::stack(out, ctx, state, 528.0, 1046.0);
    }
}

fn systems(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    // Art Book Next puts the system art behind the logotype; a left-to-right
    // wash keeps the wordmark readable over any screenshot.
    out.push(Cmd::RoundRect {
        rect: ctx.r(0.0, 0.0, 1180.0, p::HEIGHT),
        radius: 0.0,
        fill: Some(Fill::Horizontal(Gradient {
            top: Color::from_rgba8(0, 0, 0, 216),
            bottom: Color::from_rgba8(0, 0, 0, 0),
        })),
        stroke: None,
    });
    push_edge_washes(out, ctx);

    let games = state.esde_games();
    let page = state.esde_page();
    label(
        out,
        ctx,
        "Systems",
        p::MARGIN,
        140.0,
        24.0,
        white(0x88),
        Family::MulishLight,
        Weight::Regular,
        Align::Left,
    );
    label(
        out,
        ctx,
        page.title(),
        p::MARGIN - 2.0,
        244.0,
        96.0,
        p::LOGO(),
        Family::Changa,
        Weight::Medium,
        Align::Left,
    );
    let count = if games.len() == 1 {
        "1 game".to_string()
    } else {
        format!("{} games", games.len())
    };
    label(
        out,
        ctx,
        &count,
        p::MARGIN + 4.0,
        292.0,
        26.0,
        white(0x96),
        Family::MulishLight,
        Weight::Regular,
        Align::Left,
    );

    // Carousel: every system, the focused one set in the theme's logotype face.
    for (i, x, width, baseline) in carousel(state) {
        let title = state
            .esde_systems()
            .get(i)
            .map(|(page, _)| page.title().to_string())
            .unwrap_or_default();
        if i == state.esde_system {
            label(
                out,
                ctx,
                &title,
                x,
                baseline,
                46.0,
                p::LOGO(),
                Family::Changa,
                Weight::Medium,
                Align::Left,
            );
            out.push(Cmd::RoundRect {
                rect: ctx.r(x + 2.0, baseline + 14.0, width - 4.0, 3.0),
                radius: ctx.d(1.5),
                fill: Some(Fill::Solid(white(0xCC))),
                stroke: None,
            });
        } else {
            label(
                out,
                ctx,
                &title,
                x,
                baseline,
                27.0,
                white(0x5A),
                Family::MulishLight,
                Weight::Regular,
                Align::Left,
            );
        }
    }

    if games.is_empty() {
        label_center(
            out,
            ctx,
            "No apps to show yet",
            380.0,
            26.0,
            white(0x70),
            Family::MulishLight,
        );
    }
}

fn gamelist(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    let list_x = DESIGN_W - p::LIST_W;
    // The list fades out of the artwork instead of being pinned over it.
    out.push(Cmd::RoundRect {
        rect: ctx.r(list_x - p::LIST_FADE, 0.0, p::LIST_FADE, p::HEIGHT),
        radius: 0.0,
        fill: Some(Fill::Horizontal(Gradient {
            top: Color::from_rgba8(0x11, 0x11, 0x11, 0),
            bottom: Color::from_rgba8(0x11, 0x11, 0x11, 255),
        })),
        stroke: None,
    });
    out.push(Cmd::RoundRect {
        rect: ctx.r(list_x, 0.0, p::LIST_W, p::HEIGHT),
        radius: 0.0,
        fill: Some(Fill::Solid(p::LIST_TEXT_BACKGROUND())),
        stroke: None,
    });
    push_edge_washes(out, ctx);

    // Header: the system's wordmark, then how many games it holds.
    label(
        out,
        ctx,
        state.esde_page().title(),
        DESIGN_W - p::MARGIN,
        112.0,
        52.0,
        p::LIST_LOGO(),
        Family::Changa,
        Weight::Medium,
        Align::Right,
    );
    let games = state.esde_games();
    let count = if games.len() == 1 {
        "1 game".to_string()
    } else {
        format!("{} games", games.len())
    };
    label(
        out,
        ctx,
        &count,
        DESIGN_W - p::MARGIN,
        146.0,
        22.0,
        p::METADATA(),
        Family::MulishLight,
        Weight::Regular,
        Align::Right,
    );

    // The picture / box art switch.
    let chip = ctx.r(p::CHIP_X, p::CHIP_Y, p::CHIP_W, p::CHIP_H);
    out.push(Cmd::RoundRect {
        rect: chip,
        radius: ctx.d(10.0),
        fill: Some(Fill::Solid(p::HELP_BACKGROUND())),
        stroke: Some((1.0 * ctx.s, white(0x1E))),
    });
    let chip_label = match state.esde_art_mode() {
        ArtMode::Picture => "Art: picture",
        ArtMode::BoxArt => "Art: box art",
    };
    label(
        out,
        ctx,
        chip_label,
        p::CHIP_X + 26.0,
        p::CHIP_Y + 40.0,
        24.0,
        white(0xE6),
        Family::Mulish,
        Weight::Medium,
        Align::Left,
    );
    // A small swap mark on the right of the chip.
    glyph_at(
        out,
        ctx,
        Glyph::Sliders,
        p::CHIP_X + p::CHIP_W - 34.0,
        p::CHIP_Y + p::CHIP_H * 0.5,
        26.0,
        white(0x9A),
    );

    // Rows. Only fully visible rows are painted, so a partly scrolled row can
    // never spill into the header.
    let selected_row = games.iter().position(|i| *i == state.selected);
    for slot in 0..p::ROWS {
        let index = state.esde_scroll.round() as i64 + slot as i64;
        if index < 0 || index as usize >= games.len() {
            continue;
        }
        let offset = state.esde_scroll - state.esde_scroll.round();
        let top = p::ROW_TOP + (slot as f32 - offset) * p::ROW_H;
        if top < p::ROW_TOP - 6.0 || top + p::ROW_H > p::ROW_TOP + p::ROW_H * p::ROWS as f32 {
            continue;
        }
        let app_index = games[index as usize];
        let Some(app) = state.apps.get(app_index) else {
            continue;
        };
        let selected = selected_row == Some(index as usize);
        if selected {
            out.push(Cmd::RoundRect {
                rect: ctx.r(
                    list_x + p::MARGIN - 16.0,
                    top - 3.0,
                    p::LIST_W - 2.0 * p::MARGIN + 32.0,
                    p::ROW_H - 8.0,
                ),
                radius: ctx.d(6.0),
                fill: Some(Fill::Solid(p::SELECTED_BACKGROUND())),
                stroke: None,
            });
        }
        let (size, weight, color, family) = if selected {
            (27.0, Weight::Medium, p::SELECTED(), Family::Mulish)
        } else {
            (25.0, Weight::Regular, p::UNSELECTED(), Family::MulishLight)
        };
        let max_w = p::LIST_W - 2.0 * p::MARGIN - 8.0;
        let title = text::ellipsize_in(&app.label, max_w, size, weight, family);
        label(
            out,
            ctx,
            &title,
            list_x + p::MARGIN,
            top + p::ROW_H * 0.5 + size * 0.34,
            size,
            color,
            family,
            weight,
            Align::Left,
        );
    }

    // Fade the row block's ends so the list reads as a running column.
    for (y, top_color) in [(p::ROW_TOP - 10.0, 255), (p::ROW_TOP + p::ROW_H * p::ROWS as f32 - 18.0, 0)] {
        out.push(Cmd::RoundRect {
            rect: ctx.r(list_x + p::MARGIN - 16.0, y, p::LIST_W - 2.0 * p::MARGIN + 32.0, 24.0),
            radius: 0.0,
            fill: Some(Fill::Vertical(Gradient {
                top: Color::from_rgba8(0x11, 0x11, 0x11, top_color),
                bottom: Color::from_rgba8(0x11, 0x11, 0x11, 255 - top_color),
            })),
            stroke: None,
        });
    }

    if games.is_empty() {
        label(
            out,
            ctx,
            "No games in this system",
            list_x + p::MARGIN,
            p::ROW_TOP + 40.0,
            24.0,
            p::UNSELECTED(),
            Family::MulishLight,
            Weight::Regular,
            Align::Left,
        );
    }
}

fn push_edge_washes(out: &mut Vec<Cmd>, ctx: &Ctx) {
    // Dark at the top so the clock and buttons stay legible, darker at the
    // bottom under the help bar.
    out.push(Cmd::RoundRect {
        rect: ctx.r(0.0, 0.0, DESIGN_W, 130.0),
        radius: 0.0,
        fill: Some(Fill::Vertical(Gradient {
            top: Color::from_rgba8(0, 0, 0, 120),
            bottom: Color::from_rgba8(0, 0, 0, 0),
        })),
        stroke: None,
    });
    out.push(Cmd::RoundRect {
        rect: ctx.r(0.0, p::HEIGHT - 90.0, DESIGN_W, 90.0),
        radius: 0.0,
        fill: Some(Fill::Vertical(Gradient {
            top: Color::from_rgba8(0, 0, 0, 0),
            bottom: Color::from_rgba8(0, 0, 0, 130),
        })),
        stroke: None,
    });
}

fn header(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    label(
        out,
        ctx,
        &state.status.clock,
        p::MARGIN,
        58.0,
        27.0,
        p::STATUS(),
        Family::MulishLight,
        Weight::Regular,
        Align::Left,
    );

    // Battery and link state sit left of the two buttons, as in the theme's
    // status pill.
    let status = format!("{}%", state.status.battery);
    label(
        out,
        ctx,
        &status,
        p::POWER_X - 92.0,
        58.0,
        24.0,
        white(0xCC),
        Family::MulishLight,
        Weight::Regular,
        Align::Right,
    );
    glyph_at(
        out,
        ctx,
        Glyph::Wifi,
        p::POWER_X - 62.0,
        48.0,
        24.0,
        if state.status.online { white(0xCC) } else { white(0x55) },
    );

    for (x, glyph) in [(p::POWER_X, Glyph::Power), (p::GEAR_X, Glyph::Gear)] {
        out.push(Cmd::RoundRect {
            rect: ctx.r(x, p::BTN_TOP, p::BTN_W, p::BTN_H),
            radius: ctx.d(10.0),
            fill: Some(Fill::Solid(p::STATUS_BACKGROUND())),
            stroke: Some((1.0 * ctx.s, white(0x22))),
        });
        glyph_at(out, ctx, glyph, x + p::BTN_W * 0.5, p::BTN_TOP + p::BTN_H * 0.5, 26.0, white(0xDC));
    }
}

fn help(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    let hint = if state.esde_open {
        "Up / Down  game      Enter  play      Left / Right  system      Back  systems"
    } else {
        "Left / Right  system      Enter  open      Back  exit"
    };
    let size = 20.0;
    let width = text::measure_in(hint, size, Weight::Regular, Family::MulishLight);
    let pill = ctx.r(p::MARGIN, p::HEIGHT - 58.0, (width / ctx.s) + 34.0, 38.0);
    out.push(Cmd::RoundRect {
        rect: pill,
        radius: ctx.d(6.0),
        fill: Some(Fill::Solid(p::HELP_BACKGROUND())),
        stroke: None,
    });
    label(
        out,
        ctx,
        hint,
        p::MARGIN + 17.0,
        p::HEIGHT - 32.0,
        size,
        p::HELP_TEXT(),
        Family::MulishLight,
        Weight::Regular,
        Align::Left,
    );
}

#[allow(clippy::too_many_arguments)]
fn label(
    out: &mut Vec<Cmd>,
    ctx: &Ctx,
    body: &str,
    x: f32,
    baseline: f32,
    size: f32,
    color: Color,
    family: Family,
    weight: Weight,
    align: Align,
) {
    out.push(Cmd::Label {
        text: body.into(),
        x: ctx.x(x),
        baseline: ctx.y(baseline),
        size: ctx.d(size),
        color,
        weight,
        align,
        family,
    });
}

fn label_center(
    out: &mut Vec<Cmd>,
    ctx: &Ctx,
    body: &str,
    baseline: f32,
    size: f32,
    color: Color,
    family: Family,
) {
    label(
        out,
        ctx,
        body,
        DESIGN_W * 0.5,
        baseline,
        size,
        color,
        family,
        Weight::Regular,
        Align::Center,
    );
}

fn white(alpha: u8) -> Color {
    Color::from_rgba8(0xFF, 0xFF, 0xFF, alpha)
}

// ----------------------------------------------------------------- hit testing

/// Maps a design-space touch to what the ES-DE screen draws under it.
pub fn hit(state: &State, x: f32, y: f32) -> Hit {
    let in_rect = |rx: f32, ry: f32, rw: f32, rh: f32| {
        x >= rx && x <= rx + rw && y >= ry && y <= ry + rh
    };
    if in_rect(p::GEAR_X, p::BTN_TOP, p::BTN_W, p::BTN_H) {
        return Hit::Gear;
    }
    if in_rect(p::POWER_X, p::BTN_TOP, p::BTN_W, p::BTN_H) {
        return Hit::Power;
    }
    let (list_x, _w, _lw) = list_geometry();
    if state.esde_open {
        if in_rect(p::CHIP_X, p::CHIP_Y, p::CHIP_W, p::CHIP_H) {
            return Hit::ArtChip;
        }
        if x >= list_x && y >= p::ROW_TOP - 6.0 && y <= p::ROW_TOP + p::ROW_H * p::ROWS as f32 {
            let games = state.esde_games();
            let index = state.esde_scroll + (y - p::ROW_TOP) / p::ROW_H;
            let slot = index.floor().max(0.0) as usize;
            if slot < games.len() {
                return Hit::Row(games[slot]);
            }
        }
        return Hit::None;
    }
    // Each entry owns its gap, so a tap between two systems still lands on the
    // nearer one instead of falling through.
    const GAP: f32 = 58.0;
    for (i, left, width, _baseline) in carousel(state) {
        if x >= left - GAP * 0.5 && x <= left + width + GAP * 0.5 && y >= 340.0 && y <= 430.0 {
            return Hit::System(i);
        }
    }
    let _ = row_rect;
    Hit::None
}

/// Row rectangle for a slot, kept for tests and future per-row overlays.
pub fn debug_row_rect(slot: usize) -> Rect {
    row_rect(slot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{demo_apps, State};

    fn esde_state() -> State {
        let mut state = State::new(demo_apps());
        state.esde = true;
        state
    }

    #[test]
    fn system_menu_lists_every_non_empty_system() {
        let state = esde_state();
        let systems = state.esde_systems();
        assert!(!systems.is_empty());
        assert!(systems.iter().any(|(page, _)| *page == crate::model::Page::Games));
        assert!(systems.iter().all(|(_, games)| !games.is_empty()));
    }

    #[test]
    fn gamelist_rows_hit_the_game_under_the_finger() {
        let mut state = esde_state();
        state.esde_open = true;
        let games = state.esde_games();
        assert!(games.len() > 1);
        state.esde_scroll = 0.0;
        let y = p::ROW_TOP + p::ROW_H * 1.5;
        assert_eq!(hit(&state, DESIGN_W - 200.0, y), Hit::Row(games[1]));
    }

    #[test]
    fn header_buttons_stay_hittable_in_both_views() {
        let state = esde_state();
        assert_eq!(hit(&state, p::GEAR_X + 10.0, 40.0), Hit::Gear);
        assert_eq!(hit(&state, p::POWER_X + 10.0, 40.0), Hit::Power);
    }

    #[test]
    fn art_mode_picks_the_matching_artwork() {
        let mut state = esde_state();
        state.apps[0].hero = ImgId::Index(1);
        state.apps[0].boxart = ImgId::Index(2);
        state.selected = 0;
        state.esde_art = [ArtMode::Picture; 4];
        assert_eq!(focused_art(&state).0, ImgId::Index(1));
        // The system menu is always artwork behind the wordmark, whatever the
        // system's gamelist is set to.
        state.esde_art = [ArtMode::BoxArt; 4];
        assert_eq!(focused_art(&state).0, ImgId::Index(1));
        // Inside the gamelist the choice takes over.
        state.esde_open = true;
        assert_eq!(focused_art(&state).0, ImgId::Index(2));
    }
}

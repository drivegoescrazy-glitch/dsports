//! ES-DE mode — a port of Art Book Next (ES-DE Edition) for the top screen.
//!
//! The theme has two views and so does this.
//!
//! **System view** — the theme's carousel: each system's artwork is a portrait
//! tile (`itemSize 1 1` with the theme's 454x1080 artwork) at the full height
//! of the screen, the selected one centred, drawn at `systemArtColor`
//! `ffffffdd` over `systemBackgroundColor`. The system's logo lockup sits in
//! the middle (`maxSize 0.5 0.3`); here it is the system name set in the
//! theme's logotype face, Changa One Italic.
//!
//! **Gamelist view** — the `gamelist-list-screenshot-marquee` and
//! `gamelist-list-cover` variants: a `111111` column holding the system logo
//! and the game list, the artwork owning the rest of the screen (bleeding to
//! the edge for a screenshot, contained at `imageMaxSize` with
//! `imageCornerRadius 0.005` for a cover), on a `222222` — or, for the cover
//! variant, `111111` — field.
//!
//! The theme puts the list column on the left; it is mirrored to the right here
//! at the request of this launcher's owner. Every measurement still comes from
//! `aspect-ratio-32-9.xml`, mirrored about the centre.
//!
//! Only the top screen is replaced: the bottom screen keeps the widget stack
//! (or the compact PULSE tuner) exactly as the CardsNX layout draws it.

use crate::model::{ArtMode, State};
use crate::scene::{rect, Cmd, Fill, ImgId, Rect};
use crate::text::{self, Align, Family, Weight};
use crate::theme::esde as p;
use crate::ui::{glyph_at, Ctx, Glyph};
use tiny_skia::Color;

/// What the pointer landed on. Geometry lives here so the painter and the hit
/// test can never disagree.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hit {
    None,
    /// Settings, in the header chips.
    Gear,
    /// PULSE, in the header chips.
    Power,
    /// The picture / box art switch at the foot of the list column.
    ArtChip,
    /// A carousel tile: selects that system, or opens it when already selected.
    System(usize),
    /// A game row in the gamelist.
    Row(usize),
}

// --------------------------------------------------------------------- layout

/// The carousel: (system index, left edge) for every tile in reach of the
/// centre. The theme caps the 32:9 carousel at eleven items and its carousel
/// wraps, so the fan always fills the screen.
fn fan(state: &State) -> Vec<(usize, f32)> {
    let count = state.esde_systems().len();
    if count == 0 {
        return Vec::new();
    }
    let selected = state.esde_system.min(count - 1) as i32;
    let span = if count == 1 { 0 } else { p::TILE_SPAN };
    let mut out = Vec::with_capacity((span * 2 + 1) as usize);
    for offset in -span..=span {
        let index = (selected + offset).rem_euclid(count as i32) as usize;
        out.push((
            index,
            p::W * 0.5 + offset as f32 * p::TILE_W - p::TILE_W * 0.5,
        ));
    }
    out
}

/// The header chips, right-aligned: power, settings, system status.
fn header_rects(state: &State) -> [(f32, f32, f32, f32); 3] {
    let y = p::STATUS_MID - p::STATUS_H * 0.5;
    let status_w = status_width(state);
    let status_x = p::STATUS_RIGHT - status_w;
    let gear_x = status_x - 8.0 - 40.0;
    let power_x = gear_x - 8.0 - 40.0;
    [
        (power_x, y, 40.0, p::STATUS_H),
        (gear_x, y, 40.0, p::STATUS_H),
        (status_x, y, status_w, p::STATUS_H),
    ]
}

fn status_width(state: &State) -> f32 {
    let text = format!("{}%", state.status.battery);
    p::PAD_X + 24.0 + 7.0 + text::measure_in(&text, 13.0, Weight::Regular, Family::MulishLight) + 9.0 + 19.0 + p::PAD_X
}

/// The art-source chip's rectangle, at the foot of the list column.
fn art_chip_rect(state: &State) -> Rect {
    let label = art_chip_label(state.esde_art_mode());
    let w = text::measure_in(label, p::HELP_SIZE, Weight::Medium, Family::Mulish) + 22.0 + p::HELP_PAD_X * 2.0;
    let h = p::HELP_SIZE * 1.25 + p::HELP_PAD_Y * 2.0;
    rect(p::CHIP_RIGHT - w, p::HELP_BOTTOM - h, w, h)
}

fn art_chip_label(mode: ArtMode) -> &'static str {
    match mode {
        ArtMode::Picture => "ART: PICTURE",
        ArtMode::BoxArt => "ART: BOX ART",
    }
}

/// The composition the top screen uses right now. The system menu always shows
/// the carousel artwork, while the gamelist honours the system's choice.
pub fn art_mode(state: &State) -> ArtMode {
    if state.esde_open {
        state.esde_art_mode()
    } else {
        ArtMode::Picture
    }
}

/// The game artwork a system shows: the games' own picture, or their box art.
fn art_for(state: &State, app: &crate::model::AppEntry) -> ImgId {
    let preferred = match art_mode(state) {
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

/// A system's carousel tile: the theme shows the system's own artwork, so this
/// uses the best art of the game the system opens on.
fn tile_art(state: &State, system: usize) -> (ImgId, u32) {
    let systems = state.esde_systems();
    let Some((_, games)) = systems.get(system) else {
        return (ImgId::None, 0);
    };
    let Some(app) = games.first().and_then(|i| state.apps.get(*i)) else {
        return (ImgId::None, 0);
    };
    for candidate in [app.hero, app.boxart, app.icon] {
        if candidate != ImgId::None {
            return (candidate, app.seed);
        }
    }
    (ImgId::None, app.seed)
}

// -------------------------------------------------------------------- drawing

/// The artwork layer.
///
/// In the gamelist it is the field plus the game's artwork; in the system view
/// there is nothing to draw here, because the carousel tiles belong to the
/// chrome layer, so the page is the theme's `systemBackgroundColor`.
pub fn backdrop(out: &mut Vec<Cmd>, ctx: &Ctx, art: ImgId, seed: u32, mode: ArtMode, gamelist: bool) {
    if !gamelist {
        out.push(Cmd::RoundRect {
            rect: ctx.r(0.0, 0.0, p::W, p::H),
            radius: 0.0,
            fill: Some(Fill::Solid(p::SYSTEM_BACKGROUND())),
            stroke: None,
        });
        return;
    }
    // `List: Boxart` sets its background to the list colour; the screenshot
    // variants keep `gamelistListBackgroundColor`.
    let field = match mode {
        ArtMode::Picture => p::LIST_FIELD(),
        ArtMode::BoxArt => p::LIST_PANEL(),
    };
    out.push(Cmd::RoundRect {
        rect: ctx.r(0.0, 0.0, p::W, p::H),
        radius: 0.0,
        fill: Some(Fill::Solid(field)),
        stroke: None,
    });
    if art == ImgId::None {
        crate::ui::card_placeholder(
            out,
            ctx,
            ctx.r(0.0, 0.0, p::ART_AREA_W, p::H),
            0.0,
            seed,
        );
        return;
    }
    match mode {
        // `cropSize 0.69230769 1`: the screenshot owns the whole page beside
        // the list, cropped, with no rounding.
        ArtMode::Picture => out.push(Cmd::ImageCover {
            rect: ctx.r(0.0, 0.0, p::ART_AREA_W, p::H),
            radius: 0.0,
            img: art,
            alpha: 1.0,
            tint: None,
        }),
        // `imageMaxSize 0.54279015 0.86458333`: an upright cover, contained and
        // centred, with `imageCornerRadius 0.005`.
        ArtMode::BoxArt => {
            let h = p::ART_MAX_H;
            let w = h * (2.0 / 3.0);
            out.push(Cmd::ImageCover {
                rect: ctx.r(p::ART_CX - w * 0.5, (p::H - h) * 0.5, w, h),
                radius: ctx.d(p::ART_RADIUS),
                img: art,
                alpha: 1.0,
                tint: None,
            });
        }
    }
}

/// The whole ES-DE screen in one command list (preview and CPU raster path).
pub fn build(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    let (art, seed) = focused_art(state);
    backdrop(out, ctx, art, seed, art_mode(state), state.esde_open);
    chrome(out, ctx, state);
}

/// Everything that does not move with the artwork: the carousel or the list,
/// the header chips and the help pill.
pub fn chrome(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    if state.esde_open {
        gamelist(out, ctx, state);
    } else {
        carousel(out, ctx, state);
    }
    header(out, ctx, state);
    help(out, ctx, state);
    // The bottom screen is untouched by ES-DE mode: the same widget stack, or
    // the compact PULSE tuner while that is switched on.
    if state.split() {
        crate::dual::stack(out, ctx, state, 528.0, 1046.0);
    }
}

/// The system view: the carousel of system artwork with the focused system's
/// wordmark in the middle.
fn carousel(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    let mut tiles = fan(state);
    if tiles.is_empty() {
        return;
    }
    // Outermost first, so the centred tile is composited last.
    tiles.sort_by(|a, b| {
        let da = (a.1 - p::W * 0.5).abs();
        let db = (b.1 - p::W * 0.5).abs();
        db.total_cmp(&da)
    });
    for (system, left) in tiles {
        let (art, seed) = tile_art(state, system);
        let tile = ctx.r(left, 0.0, p::TILE_W, p::H);
        if art == ImgId::None {
            crate::ui::card_placeholder(out, ctx, tile, 0.0, seed);
            continue;
        }
        out.push(Cmd::ImageCover {
            rect: tile,
            radius: 0.0,
            img: art,
            alpha: p::ART_ALPHA,
            tint: None,
        });
    }

    logo(
        out,
        ctx,
        state.esde_page().title(),
        p::W * 0.5,
        p::H * 0.5,
        p::LOGO_MAX_W,
        p::LOGO_SIZE,
        p::LOGO(),
    );
}

/// The gamelist view: the list column and the system's wordmark.
fn gamelist(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    out.push(Cmd::RoundRect {
        rect: ctx.r(p::PANEL_X, 0.0, p::PANEL_W, p::H),
        radius: 0.0,
        fill: Some(Fill::Solid(p::LIST_PANEL())),
        stroke: None,
    });

    logo(
        out,
        ctx,
        state.esde_page().title(),
        p::LOGO_CX,
        p::LOGO_CY,
        p::LOGO_W,
        p::LOGO_LIST_SIZE,
        p::LIST_LOGO(),
    );

    let games = state.esde_games();
    let selected_row = games.iter().position(|i| *i == state.selected);
    let offset = state.esde_scroll - state.esde_scroll.round();
    for slot in 0..p::ROWS {
        let index = state.esde_scroll.round() as i64 + slot as i64;
        if index < 0 || index as usize >= games.len() {
            continue;
        }
        let app_index = games[index as usize];
        let Some(app) = state.apps.get(app_index) else {
            continue;
        };
        let top = p::LIST_TOP + (slot as f32 - offset) * p::ROW_H;
        // A row that would leave the theme's textlist box is not drawn: the
        // list is a fixed-height window in the source theme.
        if top < p::LIST_TOP - 0.5 || top + p::ROW_H > p::LIST_TOP + p::LIST_H + 0.5 {
            continue;
        }
        let selected = selected_row == Some(index as usize);
        if selected {
            // `selectedBackgroundColor 444444` with `selectedBackgroundMargins`.
            out.push(Cmd::RoundRect {
                rect: ctx.r(p::LIST_X - 8.0, top + 2.0, p::LIST_W + 16.0, p::ROW_H - 4.0),
                radius: ctx.d(p::RADIUS),
                fill: Some(Fill::Solid(p::SELECTED_BACKGROUND())),
                stroke: None,
            });
        }
        let (color, weight) = if selected {
            (p::SELECTED(), Weight::Medium)
        } else {
            (p::UNSELECTED(), Weight::Medium)
        };
        let title = text::ellipsize_in(&app.label, p::LIST_W, p::ROW_SIZE, weight, Family::Mulish);
        label(
            out,
            ctx,
            &title,
            p::LIST_X,
            top + p::ROW_H * 0.5 + p::ROW_SIZE * 0.34,
            p::ROW_SIZE,
            color,
            Family::Mulish,
            weight,
            Align::Left,
        );
    }

    if games.is_empty() {
        label(
            out,
            ctx,
            "No games in this system",
            p::LIST_X,
            p::LIST_TOP + p::ROW_H * 0.8,
            p::ROW_SIZE,
            p::UNSELECTED(),
            Family::Mulish,
            Weight::Medium,
            Align::Left,
        );
    }

    // The picture / box art switch, in the help pill's own language.
    let chip = art_chip_rect(state);
    out.push(Cmd::RoundRect {
        rect: chip,
        radius: ctx.d(p::RADIUS),
        fill: Some(Fill::Solid(p::HELP_BACKGROUND())),
        stroke: None,
    });
    let cy = chip.top() + chip.height() * 0.5;
    label(
        out,
        ctx,
        art_chip_label(state.esde_art_mode()),
        p::CHIP_RIGHT - chip.width() + p::HELP_PAD_X,
        (cy - ctx.oy) / ctx.s + p::HELP_SIZE * 0.34,
        p::HELP_SIZE,
        p::HELP_TEXT(),
        Family::Mulish,
        Weight::Medium,
        Align::Left,
    );
    glyph_at(
        out,
        ctx,
        Glyph::Sliders,
        (chip.right() - ctx.ox) / ctx.s - p::HELP_PAD_X - 10.0,
        (cy - ctx.oy) / ctx.s,
        17.0,
        p::HELP_ICON(),
    );
}

/// The theme's clock and system status, plus this launcher's two entry points
/// in the same chip style. The clock is hidden in the gamelist view, as the
/// theme's `scope none` does.
fn header(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    if !state.esde_open {
        let text = state.status.clock.clone();
        let w = text::measure_in(&text, p::CLOCK_SIZE, Weight::Regular, Family::MulishLight);
        chip(
            out,
            ctx,
            p::CLOCK_X - p::PAD_X,
            p::CLOCK_Y - p::PAD_Y,
            w + p::PAD_X * 2.0,
            p::CLOCK_SIZE * 1.18 + p::PAD_Y * 2.0,
        );
        label(
            out,
            ctx,
            &text,
            p::CLOCK_X,
            p::CLOCK_Y + p::CLOCK_SIZE * 0.84,
            p::CLOCK_SIZE,
            p::STATUS(),
            Family::MulishLight,
            Weight::Regular,
            Align::Left,
        );
    }

    let [(px, py, pw, ph), (gx, gy, gw, gh), (sx, sy, sw, sh)] = header_rects(state);
    for (x, y, w, h, glyph) in [
        (px, py, pw, ph, Glyph::Power),
        (gx, gy, gw, gh, Glyph::Gear),
    ] {
        chip(out, ctx, x, y, w, h);
        glyph_at(out, ctx, glyph, x + w * 0.5, y + h * 0.5, 18.0, p::STATUS());
    }

    chip(out, ctx, sx, sy, sw, sh);
    let cy = sy + sh * 0.5;
    battery(out, ctx, sx + p::PAD_X, cy, state.status.battery, p::STATUS());
    let percent = format!("{}%", state.status.battery);
    label(
        out,
        ctx,
        &percent,
        sx + p::PAD_X + 31.0,
        cy + 13.0 * 0.34,
        13.0,
        if state.status.battery <= 15 {
            Color::from_rgba8(0xFF, 0x6B, 0x6B, 0xFF)
        } else {
            p::STATUS()
        },
        Family::MulishLight,
        Weight::Regular,
        Align::Left,
    );
    glyph_at(
        out,
        ctx,
        Glyph::Wifi,
        sx + sw - p::PAD_X - 9.5,
        cy,
        19.0,
        if state.status.online {
            p::STATUS()
        } else {
            Color::from_rgba8(0xFF, 0xFF, 0xFF, 0x44)
        },
    );
}

/// The theme's help system: white key, `999999` label, on a `111111ee` pill.
fn help(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    let entries: [(&str, &str); 3] = if state.esde_open {
        [("UP/DOWN", "GAME"), ("A", "PLAY"), ("B", "BACK")]
    } else {
        [("L/R", "SYSTEM"), ("A", "OPEN"), ("B", "BACK")]
    };
    let widths: Vec<f32> = entries
        .iter()
        .map(|(key, what)| {
            text::measure_in(key, p::HELP_SIZE, Weight::Medium, Family::Mulish)
                + p::HELP_ICON_GAP
                + text::measure_in(what, p::HELP_SIZE, Weight::Regular, Family::MulishLight)
        })
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + p::HELP_GAP * (entries.len() - 1) as f32;
    let pill_w = total + p::HELP_PAD_X * 2.0;
    let pill_h = p::HELP_SIZE * 1.25 + p::HELP_PAD_Y * 2.0;
    let x = if state.esde_open {
        p::HELP_LEFT
    } else {
        (p::W - pill_w) * 0.5
    };
    let y = p::HELP_BOTTOM - pill_h;
    out.push(Cmd::RoundRect {
        rect: ctx.r(x, y, pill_w, pill_h),
        radius: ctx.d(p::RADIUS),
        fill: Some(Fill::Solid(p::HELP_BACKGROUND())),
        stroke: None,
    });
    let baseline = y + pill_h * 0.5 + p::HELP_SIZE * 0.34;
    let mut cursor = x + p::HELP_PAD_X;
    for ((key, what), width) in entries.iter().zip(widths.iter()) {
        let _ = width;
        label(
            out,
            ctx,
            key,
            cursor,
            baseline,
            p::HELP_SIZE,
            p::HELP_ICON(),
            Family::Mulish,
            Weight::Medium,
            Align::Left,
        );
        cursor += text::measure_in(key, p::HELP_SIZE, Weight::Medium, Family::Mulish) + p::HELP_ICON_GAP;
        label(
            out,
            ctx,
            what,
            cursor,
            baseline,
            p::HELP_SIZE,
            p::HELP_TEXT(),
            Family::MulishLight,
            Weight::Regular,
            Align::Left,
        );
        cursor += text::measure_in(what, p::HELP_SIZE, Weight::Regular, Family::MulishLight) + p::HELP_GAP;
    }
}

/// A `111111ee` chip with the theme's corner radius.
fn chip(out: &mut Vec<Cmd>, ctx: &Ctx, x: f32, y: f32, w: f32, h: f32) {
    out.push(Cmd::RoundRect {
        rect: ctx.r(x, y, w, h),
        radius: ctx.d(p::RADIUS),
        fill: Some(Fill::Solid(p::STATUS_BACKGROUND())),
        stroke: None,
    });
}

/// The system-status battery: outline, cap and a bar for the charge.
fn battery(out: &mut Vec<Cmd>, ctx: &Ctx, x: f32, cy: f32, percent: u8, color: Color) {
    let h = 11.0;
    let w = 21.0;
    let top = cy - h * 0.5;
    let ratio = (percent.min(100) as f32 / 100.0).max(0.12);
    out.push(Cmd::RoundRect {
        rect: ctx.r(x + 1.0, top + 0.5, (w - 3.0) * ratio, h - 1.0),
        radius: ctx.d(1.4),
        fill: Some(Fill::Solid(color)),
        stroke: None,
    });
    out.push(Cmd::RoundRect {
        rect: ctx.r(x, top, w, h),
        radius: ctx.d(2.4),
        fill: None,
        stroke: Some((1.4 * ctx.s, color)),
    });
    out.push(Cmd::RoundRect {
        rect: ctx.r(x + w + 1.0, top + h * 0.3, 2.2, h * 0.4),
        radius: ctx.d(1.0),
        fill: Some(Fill::Solid(color)),
        stroke: None,
    });
}

/// A system's wordmark, standing in for the SVG lockup the theme ships, sized
/// to the theme's logo box and shrunk if a long name would overflow it.
fn logo(
    out: &mut Vec<Cmd>,
    ctx: &Ctx,
    title: &str,
    cx: f32,
    cy: f32,
    max_w: f32,
    mut size: f32,
    color: Color,
) {
    while size > 8.0 {
        let w = text::measure_in(title, size, Weight::Medium, Family::Changa);
        if w <= max_w {
            break;
        }
        size *= 0.94;
    }
    label(
        out,
        ctx,
        title,
        cx,
        cy + size * 0.26,
        size,
        color,
        Family::Changa,
        Weight::Medium,
        Align::Center,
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

// ----------------------------------------------------------------- hit testing

/// Maps a design-space touch to what the ES-DE screen draws under it.
pub fn hit(state: &State, x: f32, y: f32) -> Hit {
    let inside = |r: (f32, f32, f32, f32)| {
        x >= r.0 && x <= r.0 + r.2 && y >= r.1 && y <= r.1 + r.3
    };
    let [(px, py, pw, ph), (gx, gy, gw, gh), _] = header_rects(state);
    if inside((px, py, pw, ph)) {
        return Hit::Power;
    }
    if inside((gx, gy, gw, gh)) {
        return Hit::Gear;
    }
    if state.esde_open {
        let chip = art_chip_rect(state);
        let chip = (chip.left(), chip.top(), chip.width(), chip.height());
        if inside(chip) {
            return Hit::ArtChip;
        }
        if x >= p::LIST_X - 16.0 && y >= p::LIST_TOP && y <= p::LIST_TOP + p::LIST_H {
            let games = state.esde_games();
            let index = state.esde_scroll + (y - p::LIST_TOP) / p::ROW_H;
            let slot = index.floor().max(0.0) as usize;
            if slot < games.len() {
                return Hit::Row(games[slot]);
            }
        }
        return Hit::None;
    }
    // The carousel: a tap on a tile selects it, a tap on the centred one opens
    // it. Taps between tiles fall to the nearer system.
    if !(0.0..=p::H).contains(&y) {
        return Hit::None;
    }
    let systems = state.esde_systems().len();
    if systems == 0 {
        return Hit::None;
    }
    let offset = ((x - p::W * 0.5) / p::TILE_W).round() as i32;
    let index = (state.esde_system.min(systems - 1) as i32 + offset).rem_euclid(systems as i32);
    Hit::System(index as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{demo_apps, Page, State};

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
        assert!(systems.iter().any(|(page, _)| *page == Page::Games));
        assert!(systems.iter().all(|(_, games)| !games.is_empty()));
    }

    /// The tile nearest the centre — the carousel wraps, so a small system
    /// list repeats and the same system can own several tiles.
    fn centre_tile(state: &State) -> (usize, f32) {
        fan(state)
            .into_iter()
            .min_by(|a, b| {
                let da = (a.1 + p::TILE_W * 0.5 - p::W * 0.5).abs();
                let db = (b.1 + p::TILE_W * 0.5 - p::W * 0.5).abs();
                da.total_cmp(&db)
            })
            .unwrap()
    }

    #[test]
    fn carousel_keeps_the_focused_tile_centred() {
        let mut state = esde_state();
        let (system, left) = centre_tile(&state);
        assert_eq!(system, state.esde_system);
        assert!((left + p::TILE_W * 0.5 - p::W * 0.5).abs() < 0.01);
        // The next system takes the centre when it is stepped to.
        state.esde_shift_system(1);
        let (moved_system, moved) = centre_tile(&state);
        assert_eq!(moved_system, state.esde_system);
        assert!((moved + p::TILE_W * 0.5 - p::W * 0.5).abs() < 0.01);
    }

    #[test]
    fn the_fan_fills_the_screen() {
        let state = esde_state();
        let tiles = fan(&state);
        let left = tiles.iter().map(|(_, x)| *x).fold(f32::MAX, f32::min);
        let right = tiles.iter().map(|(_, x)| *x + p::TILE_W).fold(f32::MIN, f32::max);
        assert!(left <= 0.5, "a tile covers the left edge, got {left}");
        assert!(right >= p::W - 0.5, "a tile covers the right edge, got {right}");
    }

    #[test]
    fn tapping_the_centred_tile_opens_that_system() {
        let state = esde_state();
        assert_eq!(
            hit(&state, p::W * 0.5, p::H * 0.5),
            Hit::System(state.esde_system)
        );
        // A tile to the right is the next system.
        let systems = state.esde_systems().len();
        let right = (state.esde_system + 1).min(systems - 1);
        if right != state.esde_system {
            assert_eq!(hit(&state, p::W * 0.5 + p::TILE_W, p::H * 0.5), Hit::System(right));
        }
    }

    #[test]
    fn gamelist_rows_hit_the_game_under_the_finger() {
        let mut state = esde_state();
        state.esde_open = true;
        let games = state.esde_games();
        assert!(games.len() > 1);
        state.esde_scroll = 0.0;
        let y = p::LIST_TOP + p::ROW_H * 1.5;
        assert_eq!(hit(&state, p::LIST_X + 40.0, y), Hit::Row(games[1]));
    }

    #[test]
    fn header_buttons_stay_hittable_in_both_views() {
        let mut state = esde_state();
        state.esde_open = true;
        let [(px, py, pw, ph), (gx, gy, gw, gh), (sx, sy, _, _)] = header_rects(&state);
        assert_eq!(hit(&state, px + pw * 0.5, py + ph * 0.5), Hit::Power);
        assert_eq!(hit(&state, gx + gw * 0.5, gy + gh * 0.5), Hit::Gear);
        // The status pill itself is not a button.
        let status = hit(&state, sx + 6.0, sy + 6.0);
        assert!(status != Hit::Power && status != Hit::Gear);
    }

    #[test]
    fn art_chip_only_exists_inside_the_gamelist() {
        let mut state = esde_state();
        // Nothing there in the system menu but the carousel.
        assert!(matches!(
            hit(&state, p::CHIP_RIGHT - 30.0, p::HELP_BOTTOM - 20.0),
            Hit::System(_)
        ));
        state.esde_open = true;
        assert_eq!(hit(&state, p::CHIP_RIGHT - 30.0, p::HELP_BOTTOM - 20.0), Hit::ArtChip);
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

    #[test]
    fn carousel_tiles_use_real_artwork() {
        let mut state = esde_state();
        let first = state.esde_systems()[0].1[0];
        state.apps[first].hero = ImgId::Index(7);
        let (art, _) = tile_art(&state, 0);
        assert_eq!(art, ImgId::Index(7));
    }
}

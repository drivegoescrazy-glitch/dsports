//! ES-DE mode — Art Book Next (ES-DE Edition) on the top screen.
//!
//! This is the theme's own composition, not an approximation of it. The
//! artwork, logos and metadata glyphs ship with the theme and are compiled
//! into the library (`assets/esde`), and every rectangle comes from
//! `theme.xml`, `colors.xml` and `aspect-ratio-32-9.xml`.
//!
//! **System view** — the carousel from `theme.xml`: 454x1080 portraits at the
//! full height of the screen on the sheet's eleven-item pitch, the selected
//! system centred, drawn at `systemArtColor` (`ffffffdd`) over black. The
//! system's own logo lockup is contained in the theme's `maxSize 0.5 0.3` box
//! in the middle of the screen.
//!
//! **Gamelist view** — `gamelist-list-metadata-screenshot-marquee` and
//! `gamelist-list-metadata-cover`: the `111111` list column on the left with
//! the logo at `0.15384615 0.13020833`, the game list under it, the artwork in
//! the band at the top right (cropped for a screenshot, contained at
//! `imageMaxSize` for a cover), and the description and metadata below it on
//! the `222222` field.
//!
//! Only the top screen is replaced: the bottom screen keeps the widget stack
//! (or the compact PULSE tuner) exactly as the CardsNX layout draws it.

use crate::model::{ArtMode, Page, State};
use crate::scene::{rect, Cmd, Fill, Icon, ImgId, Pic, Rect};
use crate::text::{self, Align, Family, Weight};
use crate::theme::esde as p;
use crate::ui::{glyph_at, Ctx, Glyph};
use tiny_skia::{Color, Pixmap};

/// What the pointer landed on. Geometry lives here so the painter and the hit
/// test can never disagree.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hit {
    None,
    /// Settings, beside the status pill.
    Gear,
    /// PULSE, beside the status pill.
    Power,
    /// The picture / box art switch at the foot of the list column.
    ArtChip,
    /// A carousel tile: selects that system, or opens it when already selected.
    System(usize),
    /// A game row in the gamelist.
    Row(usize),
}

// --------------------------------------------------------------------- assets
//
// The theme ships every asset this screen draws; they are copied from
// art-book-next-es-de (CC-BY-NC-SA) at the sizes the 32:9 sheet needs.

macro_rules! png_asset {
    ($name:ident, $file:literal) => {
        fn $name() -> Option<&'static Pixmap> {
            static PIX: std::sync::OnceLock<Option<Pixmap>> = std::sync::OnceLock::new();
            PIX.get_or_init(|| Pixmap::decode_png(include_bytes!($file)).ok())
                .as_ref()
        }
    };
}

png_asset!(art_games, "../assets/esde/art-androidgames.png");
png_asset!(art_apps, "../assets/esde/art-androidapps.png");
png_asset!(art_media, "../assets/esde/art-kodi.png");
png_asset!(art_all, "../assets/esde/art-allgames.png");
png_asset!(logo_games, "../assets/esde/logo-androidgames.png");
png_asset!(logo_apps, "../assets/esde/logo-androidapps.png");
png_asset!(logo_media, "../assets/esde/logo-kodi.png");
png_asset!(logo_all, "../assets/esde/logo-allgames.png");
png_asset!(icon_release, "../assets/esde/icon-release.png");
png_asset!(icon_players, "../assets/esde/icon-players.png");
png_asset!(icon_lastplayed, "../assets/esde/icon-lastplayed.png");
png_asset!(icon_playtime, "../assets/esde/icon-playtime.png");
png_asset!(icon_genre, "../assets/esde/icon-genre.png");
png_asset!(icon_developer, "../assets/esde/icon-developer.png");
png_asset!(icon_publisher, "../assets/esde/icon-publisher.png");
png_asset!(icon_star_on, "../assets/esde/icon-star_on.png");
png_asset!(icon_star_off, "../assets/esde/icon-star_off.png");
png_asset!(status_wifi, "../assets/esde/status-wifi.png");
png_asset!(status_full, "../assets/esde/status-battery-full.png");
png_asset!(status_high, "../assets/esde/status-battery-high.png");
png_asset!(status_medium, "../assets/esde/status-battery-medium.png");
png_asset!(status_low, "../assets/esde/status-battery-low.png");
png_asset!(status_charging, "../assets/esde/status-battery-charging.png");

/// Resolves a compiled-in theme asset for the painter.
pub fn pixmap(pic: Pic) -> Option<&'static Pixmap> {
    match pic {
        Pic::Art(0) => art_games(),
        Pic::Art(1) => art_apps(),
        Pic::Art(2) => art_media(),
        Pic::Art(3) => art_all(),
        Pic::Art(_) => None,
        Pic::Logo(0) => logo_games(),
        Pic::Logo(1) => logo_apps(),
        Pic::Logo(2) => logo_media(),
        Pic::Logo(3) => logo_all(),
        Pic::Logo(_) => None,
        Pic::Icon(Icon::Release) => icon_release(),
        Pic::Icon(Icon::Players) => icon_players(),
        Pic::Icon(Icon::LastPlayed) => icon_lastplayed(),
        Pic::Icon(Icon::PlayTime) => icon_playtime(),
        Pic::Icon(Icon::Genre) => icon_genre(),
        Pic::Icon(Icon::Developer) => icon_developer(),
        Pic::Icon(Icon::Publisher) => icon_publisher(),
        Pic::Icon(Icon::StarOn) => icon_star_on(),
        Pic::Icon(Icon::StarOff) => icon_star_off(),
        Pic::Icon(Icon::Wifi) => status_wifi(),
        Pic::Icon(Icon::BatteryFull) => status_full(),
        Pic::Icon(Icon::BatteryHigh) => status_high(),
        Pic::Icon(Icon::BatteryMedium) => status_medium(),
        Pic::Icon(Icon::BatteryLow) => status_low(),
        Pic::Icon(Icon::BatteryCharging) => status_charging(),
    }
}

#[inline]
fn full_uv() -> Rect {
    rect(0.0, 0.0, 1.0, 1.0)
}

// --------------------------------------------------------------------- layout

/// The carousel: (system index, left edge) for every tile in reach of the
/// centre. The 32:9 sheet shows eleven items and the carousel wraps, so the
/// fan always covers the screen.
fn fan(state: &State) -> Vec<(usize, f32)> {
    let count = state.esde_systems().len();
    if count == 0 {
        return Vec::new();
    }
    let selected = state.esde_system.min(count - 1) as i32;
    let mut out = Vec::with_capacity((p::TILE_SPAN * 2 + 1) as usize);
    for offset in -p::TILE_SPAN..=p::TILE_SPAN {
        let index = (selected + offset).rem_euclid(count as i32) as usize;
        let center = p::W * 0.5 + offset as f32 * p::TILE_PITCH;
        out.push((index, center - p::TILE_W * 0.5));
    }
    out
}

/// The header controls, right-aligned: power, settings, system status.
fn header_rects(state: &State) -> [(f32, f32, f32, f32); 3] {
    let status_w = status_width(state);
    let status_x = p::STATUS_RIGHT - status_w;
    let gear_x = status_x - 14.0 - 34.0;
    let power_x = gear_x - 10.0 - 34.0;
    [
        (power_x, p::STATUS_MID - 17.0, 34.0, 34.0),
        (gear_x, p::STATUS_MID - 17.0, 34.0, 34.0),
        (
            status_x,
            p::STATUS_MID - p::STATUS_H * 0.5,
            status_w,
            p::STATUS_H,
        ),
    ]
}

fn status_width(state: &State) -> f32 {
    let text = format!("{}%", state.status.battery);
    p::PAD_X
        + 22.0
        + 7.0
        + 22.0
        + 8.0
        + text::measure_in(&text, 15.2, Weight::Regular, Family::MulishLight)
        + p::PAD_X
}

/// `systemstatus` battery icon for the current charge.
fn battery_icon(percent: u8) -> Icon {
    if percent >= 90 {
        Icon::BatteryFull
    } else if percent >= 65 {
        Icon::BatteryHigh
    } else if percent >= 40 {
        Icon::BatteryMedium
    } else {
        Icon::BatteryLow
    }
}

/// The art-source chip's rectangle, at the foot of the list column.
fn art_chip_rect(state: &State) -> Rect {
    let label = art_chip_label(state.esde_art_mode());
    let w = text::measure_in(label, p::HELP_SIZE, Weight::Medium, Family::Mulish)
        + 22.0
        + p::HELP_PAD_X * 2.0;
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

// -------------------------------------------------------------------- drawing

/// The artwork layer.
///
/// In the system view there is nothing here: the carousel belongs to the chrome
/// layer, so the page is the theme's `systemBackgroundColor`. In the gamelist
/// it is the `222222` field plus the game's artwork in the band at the top
/// right — cropped for a screenshot, contained at `imageMaxSize` for a cover.
pub fn backdrop(
    out: &mut Vec<Cmd>,
    ctx: &Ctx,
    art: ImgId,
    _seed: u32,
    mode: ArtMode,
    gamelist: bool,
) {
    if !gamelist {
        out.push(Cmd::RoundRect {
            rect: ctx.r(0.0, 0.0, p::W, p::H),
            radius: 0.0,
            fill: Some(Fill::Solid(p::SYSTEM_BACKGROUND())),
            stroke: None,
        });
        return;
    }
    out.push(Cmd::RoundRect {
        rect: ctx.r(0.0, 0.0, p::W, p::H),
        radius: 0.0,
        fill: Some(Fill::Solid(p::LIST_FIELD())),
        stroke: None,
    });
    if art == ImgId::None {
        return;
    }
    let area = ctx.r(p::ART_X, p::ART_Y, p::ART_W, p::ART_H);
    match mode {
        // `gamelist-list-metadata-screenshot-marquee`: the screenshot fills the
        // band, cropped, with no rounding.
        ArtMode::Picture => out.push(Cmd::ImageCover {
            rect: area,
            radius: 0.0,
            img: art,
            alpha: 1.0,
            tint: None,
        }),
        // `gamelist-list-metadata-cover`: the cover is contained inside
        // `imageMaxSize`, centred in the band, with `imageCornerRadius 0.005`.
        ArtMode::BoxArt => {
            let max = ctx.r(
                p::ART_X + (p::ART_W - p::COVER_MAX_W) * 0.5,
                p::ART_Y + (p::ART_H - p::COVER_MAX_H) * 0.5,
                p::COVER_MAX_W,
                p::COVER_MAX_H,
            );
            out.push(Cmd::ImageContain {
                rect: max,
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
/// the header controls and the help pill.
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

/// The system view: the carousel of the theme's system artwork with the focused
/// system's logo lockup in the middle.
fn carousel(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    let mut tiles = fan(state);
    if tiles.is_empty() {
        return;
    }
    // Outermost first, so the centred tile is composited last.
    tiles.sort_by(|a, b| {
        let da = (a.1 + p::TILE_W * 0.5 - p::W * 0.5).abs();
        let db = (b.1 + p::TILE_W * 0.5 - p::W * 0.5).abs();
        db.total_cmp(&da)
    });
    let systems = state.esde_systems();
    for (system, left) in tiles {
        let Some((page, _)) = systems.get(system) else {
            continue;
        };
        out.push(Cmd::Image {
            rect: ctx.r(left, 0.0, p::TILE_W, p::H),
            radius: 0.0,
            img: ImgId::Pic(Pic::Art(page.index())),
            uv: full_uv(),
            alpha: p::ART_ALPHA,
            tint: None,
        });
    }

    logo(
        out,
        ctx,
        state.esde_page(),
        p::W * 0.5,
        p::H * 0.5,
        p::LOGO_MAX_W,
        p::LOGO_MAX_H,
        1.0,
    );
}

/// The gamelist view: the theme's list column, artwork band, description and
/// metadata.
fn gamelist(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    out.push(Cmd::RoundRect {
        rect: ctx.r(0.0, 0.0, p::PANEL_W, p::H),
        radius: 0.0,
        fill: Some(Fill::Solid(p::LIST_PANEL())),
        stroke: None,
    });

    logo(
        out,
        ctx,
        state.esde_page(),
        p::LOGO_CX,
        p::LOGO_CY,
        p::LOGO_W,
        p::LOGO_H,
        p::LIST_LOGO_ALPHA,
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
            // `selectedBackgroundColor 444444`, margins `0.00937866`.
            out.push(Cmd::RoundRect {
                rect: ctx.r(
                    p::LIST_X - p::SEL_MARGIN,
                    top + (p::ROW_H - p::SEL_H) * 0.5,
                    p::LIST_W + p::SEL_MARGIN * 2.0,
                    p::SEL_H,
                ),
                radius: ctx.d(p::RADIUS),
                fill: Some(Fill::Solid(p::SELECTED_BACKGROUND())),
                stroke: None,
            });
        }
        let color = if selected {
            p::SELECTED()
        } else {
            p::UNSELECTED()
        };
        let title = text::ellipsize_in(&app.label, p::LIST_W, p::ROW_SIZE, Weight::Medium, Family::Mulish);
        label(
            out,
            ctx,
            &title,
            p::LIST_X,
            top + p::ROW_H * 0.5 + p::ROW_SIZE * 0.34,
            p::ROW_SIZE,
            color,
            Family::Mulish,
            Weight::Medium,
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

    if let Some(app) = state.selected_app() {
        description(out, ctx, app);
        metadata(out, ctx, app);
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
    let baseline = (cy - ctx.oy) / ctx.s + p::HELP_SIZE * 0.34;
    label(
        out,
        ctx,
        art_chip_label(state.esde_art_mode()),
        p::CHIP_RIGHT - chip.width() + p::HELP_PAD_X,
        baseline,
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

/// The description block: the theme's `description` element, at its position,
/// size and type. The launcher has no synopsis, so the line carries the app's
/// own facts instead of inventing one.
fn description(out: &mut Vec<Cmd>, ctx: &Ctx, app: &crate::model::AppEntry) {
    let mut parts = Vec::new();
    if !app.version.is_empty() {
        parts.push(format!("Version {}", app.version));
    }
    if let Some(size) = human_size(app.size_bytes) {
        parts.push(size);
    }
    if parts.is_empty() {
        return;
    }
    let lines = wrap_in(
        &parts.join(" · "),
        p::DESC_W,
        p::DESC_SIZE,
        Family::MulishLight,
        Weight::Regular,
    );
    let shown = lines.len().min(4);
    let block = shown as f32 * p::DESC_LINE;
    let top = p::DESC_Y + (p::DESC_H - block).max(0.0) * 0.5;
    for (i, line) in lines.iter().take(shown).enumerate() {
        label(
            out,
            ctx,
            line,
            p::DESC_X,
            top + i as f32 * p::DESC_LINE + p::DESC_SIZE * 0.72,
            p::DESC_SIZE,
            p::DESCRIPTION(),
            Family::MulishLight,
            Weight::Regular,
            Align::Left,
        );
    }
}

/// The metadata grid: releasedate, players, last played and play time in the
/// first column; rating, genre, developer and publisher in the second — the
/// theme's 32:9 arrangement. Values the launcher does not know keep ES-DE's
/// own defaults.
fn metadata(out: &mut Vec<Cmd>, ctx: &Ctx, app: &crate::model::AppEntry) {
    let left = [
        (Icon::Release, "Unknown".to_string()),
        (Icon::Players, "Not Set".to_string()),
        (Icon::LastPlayed, last_played(app.last_played_min)),
        (Icon::PlayTime, play_time(app.play_ms)),
    ];
    for (i, (icon, value)) in left.iter().enumerate() {
        let y = p::META_Y + i as f32 * p::META_DY;
        icon_at(out, ctx, *icon, p::META_X, y - p::META_ICON * 0.5);
        meta_label(out, ctx, value, p::META_TEXT_X, y);
    }

    // `rating size 0 0.05` — five stars, none filled without a rating.
    for i in 0..5 {
        icon_at(
            out,
            ctx,
            Icon::StarOff,
            p::META2_X + i as f32 * p::META_ICON,
            p::META_Y - p::META_ICON * 0.5,
        );
    }
    let right = [
        (Icon::Genre, "Not Set".to_string()),
        (Icon::Developer, "Not Set".to_string()),
        (Icon::Publisher, "Not Set".to_string()),
    ];
    for (i, (icon, value)) in right.iter().enumerate() {
        let y = p::META_Y + (i + 1) as f32 * p::META_DY;
        icon_at(out, ctx, *icon, p::META2_X, y - p::META_ICON * 0.5);
        meta_label(out, ctx, value, p::META2_TEXT_X, y);
    }
}

fn meta_label(out: &mut Vec<Cmd>, ctx: &Ctx, value: &str, x: f32, cy: f32) {
    label(
        out,
        ctx,
        value,
        x,
        cy + p::META_SIZE * 0.34,
        p::META_SIZE,
        p::METADATA(),
        Family::Mulish,
        Weight::Medium,
        Align::Left,
    );
}

fn icon_at(out: &mut Vec<Cmd>, ctx: &Ctx, icon: Icon, x: f32, y: f32) {
    out.push(Cmd::Image {
        rect: ctx.r(x, y, p::META_ICON, p::META_ICON),
        radius: 0.0,
        img: ImgId::Pic(Pic::Icon(icon)),
        uv: full_uv(),
        alpha: p::META_ICON_ALPHA,
        tint: None,
    });
}

/// The theme's clock and system status, plus this launcher's two entry points
/// as plain white indicators. The clock is hidden in the gamelist view, as the
/// theme's `scope none` does.
fn header(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    if !state.esde_open {
        let text = state.status.clock.clone();
        let w = text::measure_in(&text, p::CLOCK_SIZE, Weight::Regular, Family::MulishLight);
        chip(
            out,
            ctx,
            p::CLOCK_X - p::PAD_X,
            p::CLOCK_Y - p::CLOCK_PAD_Y,
            w + p::PAD_X * 2.0,
            p::CLOCK_SIZE * 1.18 + p::CLOCK_PAD_Y * 2.0,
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
        glyph_at(out, ctx, glyph, x + w * 0.5, y + h * 0.5, 20.0, p::STATUS());
    }

    chip(out, ctx, sx, sy, sw, sh);
    let cy = sy + sh * 0.5;
    let icon_y = cy - 11.0;
    status_icon(out, ctx, Icon::Wifi, sx + p::PAD_X, icon_y, state.status.online);
    status_icon(
        out,
        ctx,
        battery_icon(state.status.battery),
        sx + p::PAD_X + 29.0,
        icon_y,
        true,
    );
    let percent = format!("{}%", state.status.battery);
    label(
        out,
        ctx,
        &percent,
        sx + p::PAD_X + 59.0,
        cy + 15.2 * 0.34,
        15.2,
        if state.status.battery <= 15 {
            Color::from_rgba8(0xFF, 0x6B, 0x6B, 0xFF)
        } else {
            p::STATUS()
        },
        Family::MulishLight,
        Weight::Regular,
        Align::Left,
    );
}

fn status_icon(out: &mut Vec<Cmd>, ctx: &Ctx, icon: Icon, x: f32, y: f32, lit: bool) {
    out.push(Cmd::Image {
        rect: ctx.r(x, y, 22.0, 22.0),
        radius: 0.0,
        img: ImgId::Pic(Pic::Icon(icon)),
        uv: full_uv(),
        alpha: if lit { 1.0 } else { 0.27 },
        tint: None,
    });
}

/// The theme's help system: a white round key, a `999999` label, on a `111111ee`
/// pill.
fn help(out: &mut Vec<Cmd>, ctx: &Ctx, state: &State) {
    let entries: [(&str, &str); 3] = if state.esde_open {
        [("UP/DOWN", "GAME"), ("A", "PLAY"), ("B", "BACK")]
    } else {
        [("L/R", "SYSTEM"), ("A", "OPEN"), ("B", "BACK")]
    };
    let badge = p::HELP_SIZE * 1.45;
    let key_size = p::HELP_SIZE * 0.62;
    let widths: Vec<f32> = entries
        .iter()
        .map(|(key, what)| {
            let key_w = if key.chars().count() <= 1 {
                badge
            } else {
                text::measure_in(key, key_size, Weight::Medium, Family::Mulish) + 18.0
            };
            key_w
                + p::HELP_ICON_GAP
                + text::measure_in(what, p::HELP_SIZE, Weight::Regular, Family::MulishLight)
        })
        .collect();
    let total: f32 = widths.iter().sum::<f32>() + p::HELP_GAP * (entries.len() - 1) as f32;
    let pill_w = total + p::HELP_PAD_X * 2.0;
    let pill_h = badge + p::HELP_PAD_Y * 2.0;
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
    let mid = y + pill_h * 0.5;
    let mut cursor = x + p::HELP_PAD_X;
    for (key, what) in entries.iter() {
        let key_w = if key.chars().count() <= 1 {
            badge
        } else {
            text::measure_in(key, key_size, Weight::Medium, Family::Mulish) + 18.0
        };
        out.push(Cmd::RoundRect {
            rect: ctx.r(cursor, mid - badge * 0.5, key_w, badge),
            radius: ctx.d(badge * 0.5),
            fill: Some(Fill::Solid(p::HELP_ICON())),
            stroke: None,
        });
        label(
            out,
            ctx,
            key,
            cursor + key_w * 0.5,
            mid + key_size * 0.34,
            key_size,
            Color::from_rgba8(0x11, 0x11, 0x11, 0xFF),
            Family::Mulish,
            Weight::Medium,
            Align::Center,
        );
        cursor += key_w + p::HELP_ICON_GAP;
        label(
            out,
            ctx,
            what,
            cursor,
            mid + p::HELP_SIZE * 0.34,
            p::HELP_SIZE,
            p::HELP_TEXT(),
            Family::MulishLight,
            Weight::Regular,
            Align::Left,
        );
        cursor += text::measure_in(what, p::HELP_SIZE, Weight::Regular, Family::MulishLight)
            + p::HELP_GAP;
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

/// A system's logo lockup from the theme, contained in the element's `maxSize`
/// box exactly as ES-DE scales it.
#[allow(clippy::too_many_arguments)]
fn logo(
    out: &mut Vec<Cmd>,
    ctx: &Ctx,
    page: Page,
    cx: f32,
    cy: f32,
    max_w: f32,
    max_h: f32,
    alpha: f32,
) {
    let pic = Pic::Logo(page.index());
    let Some(pixmap) = pixmap(pic) else {
        return;
    };
    let (iw, ih) = (pixmap.width() as f32, pixmap.height() as f32);
    if iw < 1.0 || ih < 1.0 {
        return;
    }
    let scale = (max_w / iw).min(max_h / ih);
    let (w, h) = (iw * scale, ih * scale);
    out.push(Cmd::Image {
        rect: ctx.r(cx - w * 0.5, cy - h * 0.5, w, h),
        radius: 0.0,
        img: ImgId::Pic(pic),
        uv: full_uv(),
        alpha,
        tint: None,
    });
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

// -------------------------------------------------------------------- helpers

fn wrap_in(
    text: &str,
    max_w: f32,
    size: f32,
    family: Family,
    weight: Weight,
) -> Vec<String> {
    let mut out = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && text::measure_in(&candidate, size, weight, family) > max_w {
                out.push(std::mem::take(&mut line));
                line = word.to_string();
            } else {
                line = candidate;
            }
        }
        out.push(line);
    }
    out
}

fn human_size(bytes: u64) -> Option<String> {
    if bytes == 0 {
        return None;
    }
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    let b = bytes as f64;
    Some(if b >= GB {
        format!("{:.1} GB", b / GB)
    } else {
        format!("{:.1} MB", b / MB)
    })
}

fn play_time(ms: u64) -> String {
    if ms == 0 {
        return "None".into();
    }
    let mins = ms / 60_000;
    if mins < 60 {
        format!("{mins}m")
    } else {
        format!("{}h {}m", mins / 60, mins % 60)
    }
}

/// `displayRelative` last-played, the same wording the launcher uses elsewhere.
fn last_played(minutes: u64) -> String {
    if minutes == 0 {
        return "Never".into();
    }
    if minutes < 60 {
        format!("{minutes}m ago")
    } else if minutes < 1440 {
        format!("{}h ago", minutes / 60)
    } else {
        format!("{}d ago", minutes / 1440)
    }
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
        if x >= p::LIST_X - p::SEL_MARGIN
            && x <= p::LIST_X + p::LIST_W + p::SEL_MARGIN
            && y >= p::LIST_TOP
            && y <= p::LIST_TOP + p::LIST_H
        {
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
    let offset = ((x - p::W * 0.5) / p::TILE_PITCH).round() as i32;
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
    fn every_theme_asset_decodes() {
        for page in 0..4 {
            assert!(pixmap(Pic::Art(page)).is_some(), "artwork {page}");
            assert!(pixmap(Pic::Logo(page)).is_some(), "logo {page}");
        }
        for icon in [
            Icon::Release,
            Icon::Players,
            Icon::LastPlayed,
            Icon::PlayTime,
            Icon::Genre,
            Icon::Developer,
            Icon::Publisher,
            Icon::StarOn,
            Icon::StarOff,
            Icon::Wifi,
            Icon::BatteryFull,
            Icon::BatteryHigh,
            Icon::BatteryMedium,
            Icon::BatteryLow,
            Icon::BatteryCharging,
        ] {
            assert!(pixmap(Pic::Icon(icon)).is_some(), "icon {icon:?}");
        }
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
        let right = tiles
            .iter()
            .map(|(_, x)| *x + p::TILE_W)
            .fold(f32::MIN, f32::max);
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
        let systems = state.esde_systems().len();
        let right = (state.esde_system + 1).min(systems - 1);
        if right != state.esde_system {
            assert_eq!(
                hit(&state, p::W * 0.5 + p::TILE_PITCH, p::H * 0.5),
                Hit::System(right)
            );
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
        let status = hit(&state, sx + 6.0, sy + 6.0);
        assert!(status != Hit::Power && status != Hit::Gear);
    }

    #[test]
    fn art_chip_only_exists_inside_the_gamelist() {
        let mut state = esde_state();
        assert!(matches!(
            hit(&state, p::CHIP_RIGHT - 30.0, p::HELP_BOTTOM - 20.0),
            Hit::System(_)
        ));
        state.esde_open = true;
        assert_eq!(
            hit(&state, p::CHIP_RIGHT - 30.0, p::HELP_BOTTOM - 20.0),
            Hit::ArtChip
        );
    }

    #[test]
    fn art_mode_picks_the_matching_artwork() {
        let mut state = esde_state();
        state.apps[0].hero = ImgId::Index(1);
        state.apps[0].boxart = ImgId::Index(2);
        state.selected = 0;
        state.esde_art = [ArtMode::Picture; 4];
        assert_eq!(focused_art(&state).0, ImgId::Index(1));
        // The system menu is always artwork behind the logo, whatever the
        // system's gamelist is set to.
        state.esde_art = [ArtMode::BoxArt; 4];
        assert_eq!(focused_art(&state).0, ImgId::Index(1));
        state.esde_open = true;
        assert_eq!(focused_art(&state).0, ImgId::Index(2));
    }

    #[test]
    fn the_carousel_draws_the_theme_artwork() {
        let state = esde_state();
        let systems = state.esde_systems();
        let page = systems[0].0.clone();
        assert_eq!(pixmap(Pic::Art(page.index())).map(|p| p.width()), Some(454));
    }

    #[test]
    fn dates_and_play_time_read_like_the_theme() {
        assert_eq!(last_played(0), "Never");
        assert_eq!(last_played(2100), "1d ago");
        assert_eq!(last_played(180), "3h ago");
        assert_eq!(play_time(0), "None");
        assert_eq!(play_time(90 * 60_000), "1h 30m");
        assert_eq!(human_size(0), None);
        assert_eq!(human_size(2 * 1024 * 1024 * 1024).as_deref(), Some("2.0 GB"));
    }
}

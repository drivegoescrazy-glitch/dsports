//! Palette and metrics, ported from the v1.0.1 `Look.kt` and measured off the
//! CardsNX reference frame (1280x720) so the Rust port keeps the same identity.

use tiny_skia::Color;

#[inline]
pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba8(r, g, b, a)
}

#[inline]
pub fn white(a: u8) -> Color {
    rgba(255, 255, 255, a)
}

#[inline]
pub fn black(a: u8) -> Color {
    rgba(6, 4, 12, a)
}

pub struct Palette;

impl Palette {
    #[allow(non_snake_case)]
    pub fn TEXT() -> Color {
        rgba(0xF7, 0xF3, 0xFF, 0xFF)
    }
    #[allow(non_snake_case)]
    pub fn TEXT_DIM() -> Color {
        rgba(0xC3, 0xB8, 0xD8, 0xFF)
    }
    #[allow(non_snake_case)]
    pub fn TEXT_FAINT() -> Color {
        rgba(0x8E, 0x83, 0xA6, 0xFF)
    }
    #[allow(non_snake_case)]
    pub fn ACCENT() -> Color {
        rgba(0xB4, 0x5C, 0xFF, 0xFF)
    }
    #[allow(non_snake_case)]
    pub fn AMBER() -> Color {
        rgba(0xE9, 0xB5, 0x6B, 0xFF)
    }
    #[allow(non_snake_case)]
    pub fn DANGER() -> Color {
        rgba(0xFF, 0x6B, 0x6B, 0xFF)
    }
    #[allow(non_snake_case)]
    pub fn WARN() -> Color {
        rgba(0xFF, 0xC4, 0x6B, 0xFF)
    }
    #[allow(non_snake_case)]
    pub fn GOOD() -> Color {
        rgba(0xEF, 0xFA, 0xF2, 0xFF)
    }
    #[allow(non_snake_case)]
    pub fn PANEL() -> Color {
        rgba(0x14, 0x10, 0x20, 0xFF)
    }
}

/// Everything is laid out in a 1920x1080 design space and scaled to the surface,
/// so the same numbers hold on a phone, a tablet and a 16:9 handheld.
pub const DESIGN_W: f32 = 1920.0;
pub const DESIGN_H: f32 = 1080.0;

#[derive(Clone, Copy, Debug)]
pub struct Metrics {
    /// Design-space to pixel scale.
    pub s: f32,
    /// Letterbox offset for aspect ratios that are not 16:9.
    pub ox: f32,
    pub oy: f32,
    pub w: f32,
    pub h: f32,
}

impl Metrics {
    pub fn new(width: f32, height: f32) -> Self {
        // Cover the surface: fill the whole window, crop the design box.
        let sx = width / DESIGN_W;
        let sy = height / DESIGN_H;
        let s = sx.max(sy);
        Metrics {
            s,
            ox: (width - DESIGN_W * s) * 0.5,
            oy: (height - DESIGN_H * s) * 0.5,
            w: width,
            h: height,
        }
    }

    #[inline]
    pub fn px(&self, v: f32) -> f32 {
        v * self.s
    }
}

/// Art Book Next (ES-DE Edition) palette and metrics.
///
/// Everything here is transcribed from the theme itself: `colors.xml` (the
/// `dark-*` scheme), `theme.xml` (views and variants) and
/// `aspect-ratio-32-9.xml` at the `medium` font size — the sheet the
/// launcher's 1920x520 top screen falls into. The theme states every position
/// as a fraction of the screen, so the fractions are carried into that box
/// unchanged instead of being re-drawn; only the ES-DE screen reads this
/// module, CardsNX keeps `Palette`.
pub mod esde {
    use super::rgba;
    use tiny_skia::Color;

    // --- colors.xml, scheme "dark-*" ---------------------------------------
    /// `systemBackgroundColor`.
    pub fn SYSTEM_BACKGROUND() -> Color {
        rgba(0x00, 0x00, 0x00, 0xFF)
    }
    /// `systemArtColor` is `ffffffdd`: the carousel artwork sits at 87% over
    /// black, which is how the theme dims it without a scrim.
    pub const ART_ALPHA: f32 = 0xDD as f32 / 255.0;
    /// `systemLogoColor`.
    pub fn LOGO() -> Color {
        rgba(0xFF, 0xFF, 0xFF, 0xFF)
    }
    /// `gamelistListLogoColor` — `ffffffaa`.
    pub const LIST_LOGO_ALPHA: f32 = 0xAA as f32 / 255.0;
    /// `gamelistListBackgroundColor` — the field the artwork sits on.
    pub fn LIST_FIELD() -> Color {
        rgba(0x22, 0x22, 0x22, 0xFF)
    }
    /// `gamelistListTextlistBackgroundColor` — the list column.
    pub fn LIST_PANEL() -> Color {
        rgba(0x11, 0x11, 0x11, 0xFF)
    }
    /// `gamelistListTextlistSelectedColor`.
    pub fn SELECTED() -> Color {
        rgba(0xFF, 0xFF, 0xFF, 0xFF)
    }
    /// `gamelistListTextlistSelectedBackgroundColor` — `444444`.
    pub fn SELECTED_BACKGROUND() -> Color {
        rgba(0x44, 0x44, 0x44, 0xFF)
    }
    /// `gamelistListTextlistUnselectedColor` — `ffffff55`.
    pub fn UNSELECTED() -> Color {
        rgba(0xFF, 0xFF, 0xFF, 0x55)
    }
    /// `gamelistListDescriptionColor` — `ffffffee`.
    pub fn DESCRIPTION() -> Color {
        rgba(0xFF, 0xFF, 0xFF, 0xEE)
    }
    /// `gamelistListMetadataColor` — `ffffff88`.
    pub fn METADATA() -> Color {
        rgba(0xFF, 0xFF, 0xFF, 0x88)
    }
    /// `gamelistListMetadataIconColor` / `gamelistListRatingColor` — `ffffff33`.
    pub const META_ICON_ALPHA: f32 = 0x33 as f32 / 255.0;

    // --- help + status ------------------------------------------------------
    /// `helpBackgroundColor` — `111111ee`.
    pub fn HELP_BACKGROUND() -> Color {
        rgba(0x11, 0x11, 0x11, 0xEE)
    }
    /// `helpTextColor`.
    pub fn HELP_TEXT() -> Color {
        rgba(0x99, 0x99, 0x99, 0xFF)
    }
    /// `helpIconColor`.
    pub fn HELP_ICON() -> Color {
        rgba(0xFF, 0xFF, 0xFF, 0xFF)
    }
    /// `statusColor`.
    pub fn STATUS() -> Color {
        rgba(0xFF, 0xFF, 0xFF, 0xFF)
    }
    /// `statusBackgroundColor` — `111111ee`.
    pub fn STATUS_BACKGROUND() -> Color {
        rgba(0x11, 0x11, 0x11, 0xEE)
    }

    // --- geometry -----------------------------------------------------------
    // The top screen is a 1920x520 strip inside the 1920x1080 design grid.
    pub const W: f32 = 1920.0;
    pub const H: f32 = 520.0;

    /// clock pos `0.02211538 0.04791667` — `23 23` on the 1706x480 sheet.
    pub const CLOCK_X: f32 = 42.5;
    pub const CLOCK_Y: f32 = 24.9;
    /// `${clockFontSize}` medium — `0.02916667`.
    pub const CLOCK_SIZE: f32 = 15.2;
    pub const CLOCK_PAD_Y: f32 = 8.7;
    /// systemstatus pos `0.98076923 0.0625` (origin `1 0.5`) — `1020 30`.
    pub const STATUS_RIGHT: f32 = 1883.1;
    pub const STATUS_MID: f32 = 32.5;
    /// `${systemStatusHeight}` medium `0.04166667` plus its vertical padding —
    /// `20 + 2*5` on the sheet.
    pub const STATUS_H: f32 = 32.5;
    pub const STATUS_PAD_Y: f32 = 5.4;
    /// `backgroundCornerRadius` 0.0025 on the 32:9 sheet.
    pub const RADIUS: f32 = 1.3;
    pub const PAD_X: f32 = 7.9;

    /// `${helpsystemFontSize}` medium `0.04583333` × `entryRelativeScale` 0.7.
    pub const HELP_SIZE: f32 = 16.7;
    /// `backgroundHorizontalPadding` `0.0058617`.
    pub const HELP_PAD_X: f32 = 11.3;
    /// `backgroundVerticalPadding` `0.01458333`.
    pub const HELP_PAD_Y: f32 = 7.6;
    /// `entrySpacing` `0.007034`.
    pub const HELP_GAP: f32 = 13.5;
    /// `iconTextSpacing` `0.0029308`.
    pub const HELP_ICON_GAP: f32 = 5.6;
    /// Both help systems anchor at `0.9375` of the screen height — `450`.
    pub const HELP_BOTTOM: f32 = 487.5;
    /// The gamelist help sits at `0.03365385` — `35`.
    pub const HELP_LEFT: f32 = 64.6;

    // System view — `theme.xml` carousel (`itemSize 1 1`, `imageColor
    // ffffffdd`) with the 32:9 sheet's `maxItemCount 11`. The theme ships its
    // system art as 454x1080 portraits, so a tile is that portrait at the full
    // height of the screen and the eleven slots are the theme's pitch.
    pub const TILE_W: f32 = 218.7;
    pub const TILE_PITCH: f32 = W / 11.0;
    pub const TILE_SPAN: i32 = 5;
    /// system-logo `maxSize 0.5 0.3`.
    pub const LOGO_MAX_W: f32 = 960.0;
    pub const LOGO_MAX_H: f32 = 156.0;

    // Gamelist view — `gamelist-list-metadata-screenshot-marquee` /
    // `gamelist-list-metadata-cover`, on the left exactly as the theme has it.
    /// `gamelist-background` size `0.30769231 1` — `320 480`.
    pub const PANEL_W: f32 = 590.8;
    /// textlist pos `0.03365385 0.26041667` — `35 125`.
    pub const LIST_X: f32 = 64.6;
    pub const LIST_TOP: f32 = 135.4;
    /// textlist size `0.22115385 0.57083333` — `230 274`.
    pub const LIST_W: f32 = 424.6;
    pub const LIST_H: f32 = 296.8;
    /// `${gamelistFontSize}` medium `0.0375` and `lineSpacing` `1.86111111`.
    pub const ROW_SIZE: f32 = 19.5;
    pub const ROW_H: f32 = 36.3;
    /// Whole rows that fit inside the theme's textlist box.
    pub const ROWS: usize = 8;
    /// `selectedBackgroundMargins` `0.00937866` and `selectorHeight` 1.5×.
    pub const SEL_MARGIN: f32 = 18.0;
    pub const SEL_H: f32 = 29.25;
    /// logo pos `0.15384615 0.13020833`, `maxSize 0.22115385 0.10416667`.
    pub const LOGO_CX: f32 = 295.4;
    pub const LOGO_CY: f32 = 67.7;
    pub const LOGO_W: f32 = 424.6;
    pub const LOGO_H: f32 = 54.2;
    /// game-art pos `0.65384615 0.63541667`, `cropSize 0.69230769
    /// 0.63541667` — the band at the top right, flush with the list column.
    pub const ART_X: f32 = 590.8;
    pub const ART_Y: f32 = 0.0;
    pub const ART_W: f32 = 1329.2;
    pub const ART_H: f32 = 330.4;
    pub const ART_RADIUS: f32 = 2.6;
    /// `imageMaxSize 0.45528846 0.5625` — the contained cover in the band.
    pub const COVER_MAX_W: f32 = 874.2;
    pub const COVER_MAX_H: f32 = 292.5;
    /// description pos `0.34134615 0.69791667`, size `0.28846154 0.25`,
    /// fontSize medium `0.0375` with `lineSpacing` `1.66666667`.
    pub const DESC_X: f32 = 655.4;
    pub const DESC_Y: f32 = 362.9;
    pub const DESC_W: f32 = 553.8;
    pub const DESC_H: f32 = 130.0;
    pub const DESC_SIZE: f32 = 19.5;
    pub const DESC_LINE: f32 = 32.5;
    /// metadata icons pos `0.67307692` / `0.82692308`, rows 0.73125, with the
    /// medium `gamelistMetadataFontSize` 0.02916667 and 0.05-high icons.
    pub const META_X: f32 = 1292.3;
    pub const META_TEXT_X: f32 = 1355.1;
    pub const META2_X: f32 = 1587.7;
    pub const META2_TEXT_X: f32 = 1650.5;
    pub const META_Y: f32 = 380.3;
    pub const META_DY: f32 = 32.5;
    pub const META_SIZE: f32 = 15.2;
    pub const META_ICON: f32 = 26.0;
    /// Right margin of the list column's chrome, mirrored from `35`.
    pub const CHIP_RIGHT: f32 = 563.8;
}


// The CardsNX source (projects/cards/src/CardsActivity.cpp) lays out on
// 1280x720. This port works in 1920x1080, so every number below is the source
// constant multiplied by 1.5 and named the same way.
pub mod m {
    // Top bar (kTopY 47, kCircle 77) ------------------------------------------
    pub const BTN_D: f32 = 115.5;
    pub const TOP_MARGIN: f32 = 70.5;
    pub const BTN_GAP: f32 = 12.0;
    /// kMenuX / kDiscordX / kSortX.
    pub const BAR_MENU_X: f32 = 201.0;
    pub const BAR_DISCORD_X: f32 = 328.5;
    pub const BAR_SORT_X: f32 = 456.0;
    /// kPillRight: the title pill ends here, everything right of it is a circle.
    pub const BAR_PILL_LEFT: f32 = 558.0;
    pub const BAR_PILL_RIGHT: f32 = 1308.0;
    /// kBellX / kMusicX / kPowerX / kGearX.
    pub const BAR_BELL_X: f32 = 1362.0;
    pub const BAR_MUSIC_X: f32 = 1464.0;
    pub const BAR_POWER_X: f32 = 1591.5;
    pub const BAR_GEAR_X: f32 = 1719.0;

    // Cards (kCardW 240, kCardH 340, grow 10x14, mid 291, pitch 250) ----------
    /// Focused card height; neighbours are kCardH tall.
    pub const CARD_H: f32 = 531.0;
    pub const CARD_RATIO: f32 = 240.0 / 354.0;
    pub const CARD_BACK_SCALE: f32 = 0.80;
    pub const CARD_BACK_DROP: f32 = 10.5;
    pub const CARD_GAP: f32 = 15.0;
    pub const CARD_RADIUS: f32 = 39.0;
    /// Mid line 291 puts the focused card's top at 114 in source space.
    pub const CARD_ROW_TOP: f32 = 171.0;

    // Panel (kPanel 186,503 907x207, radius 35) -------------------------------
    pub const PANEL_W: f32 = 1360.5;
    pub const PANEL_H: f32 = 310.5;
    pub const PANEL_RADIUS: f32 = 52.5;
    pub const PANEL_TOP: f32 = 754.5;

    // Dual screen widgets -----------------------------------------------------
    pub const WIDGET_GAP: f32 = 20.0;
    pub const WIDGET_RADIUS: f32 = 34.0;
}

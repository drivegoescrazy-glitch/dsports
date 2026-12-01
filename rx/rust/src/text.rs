//! Text: the launcher ships no font, it borrows the platform one (Roboto on
//! Android, DejaVu on the preview host) and rasterises outlines straight into
//! the frame. No atlas, no system text APIs, no Kotlin.
//!
//! Two families ship in the APK: the launcher's own Inter faces and the ones
//! Art Book Next (ES-DE) uses for its top screen — Mulish Light/Medium for copy
//! and Changa One Italic for the system wordmarks.

use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
use std::sync::OnceLock;
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Transform};

/// Where the platform keeps its sans face. OEM builds rename or drop Roboto, so
/// several paths are tried; a device with none of them renders without text
/// instead of aborting the process.
const ANDROID_REGULAR: &[&str] = &[
    "/system/fonts/Roboto-Regular.ttf",
    "/system/fonts/Roboto.ttf",
    "/system/fonts/NotoSans-Regular.ttf",
    "/system/fonts/DroidSans.ttf",
    "/system/fonts/SamsungOneUI-Regular.ttf",
];

const ANDROID_MEDIUM: &[&str] = &[
    "/system/fonts/Roboto-Medium.ttf",
    "/system/fonts/NotoSans-Medium.ttf",
    "/system/fonts/SamsungOneUI-Medium.ttf",
];

const ANDROID_BOLD: &[&str] = &[
    "/system/fonts/Roboto-Bold.ttf",
    "/system/fonts/NotoSans-Bold.ttf",
    "/system/fonts/SamsungOneUI-Bold.ttf",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weight {
    Regular,
    Medium,
    Bold,
}

/// Which bundled face to rasterise with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
    /// The launcher's Inter faces (CardsNX home screen).
    Interface,
    /// Art Book Next's Mulish Light — body copy on the ES-DE screen.
    MulishLight,
    /// Art Book Next's Mulish Medium — selected rows and headings.
    Mulish,
    /// Art Book Next's Changa One Italic — system and gamelist wordmarks.
    Changa,
}

impl Weight {
    fn host_paths(self) -> &'static [&'static str] {
        match self {
            Weight::Regular => &[
                "/opt/freestyle/python/lib/python3.12/site-packages/matplotlib/mpl-data/fonts/ttf/DejaVuSans.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                "/usr/share/fonts/TTF/DejaVuSans.ttf",
            ],
            Weight::Medium => &[
                "/opt/freestyle/python/lib/python3.12/site-packages/matplotlib/mpl-data/fonts/ttf/DejaVuSans.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            ],
            Weight::Bold => &[
                "/opt/freestyle/python/lib/python3.12/site-packages/matplotlib/mpl-data/fonts/ttf/DejaVuSans-Bold.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            ],
        }
    }
}

pub struct Fonts {
    regular: Option<FontVec>,
    medium: Option<FontVec>,
    bold: Option<FontVec>,
    mulish_light: Option<FontVec>,
    mulish: Option<FontVec>,
    changa: Option<FontVec>,
}

static FONTS: OnceLock<Fonts> = OnceLock::new();

/// Where the shell unpacked the bundled faces (`<filesDir>/fonts`).
static FONT_DIR: OnceLock<String> = OnceLock::new();

pub fn set_font_dir(dir: &str) {
    let _ = FONT_DIR.set(dir.to_string());
}

fn load_first(paths: &[&str]) -> Option<FontVec> {
    for path in paths {
        if let Ok(bytes) = std::fs::read(path) {
            if let Ok(font) = FontVec::try_from_vec(bytes) {
                return Some(font);
            }
        }
    }
    None
}

/// One of the faces the APK ships. On the host the preview binary points
/// `NXS_FONT_DIR` at `app/src/main/assets/fonts`, so a headless render uses the
/// exact same files as the device.
fn bundled(name: &str) -> Option<FontVec> {
    #[cfg(target_os = "android")]
    {
        let dir = FONT_DIR.get().cloned().unwrap_or_default();
        if dir.is_empty() {
            return None;
        }
        load_first(&[format!("{dir}/fonts/{name}").as_str()])
    }
    #[cfg(not(target_os = "android"))]
    {
        if let Some(dir) = std::env::var("NXS_FONT_DIR").ok().filter(|d| !d.is_empty()) {
            if let Some(font) = load_first(&[format!("{dir}/{name}").as_str()]) {
                return Some(font);
            }
        }
        load_first(&[format!("app/src/main/assets/fonts/{name}").as_str()])
    }
}

impl Fonts {
    pub fn get() -> &'static Fonts {
        FONTS.get_or_init(|| {
            #[cfg(target_os = "android")]
            let (regular, medium, bold) = (
                bundled("Inter-500.ttf").or_else(|| load_first(ANDROID_REGULAR)),
                bundled("Inter-600.ttf").or_else(|| load_first(ANDROID_MEDIUM)),
                bundled("Inter-700.ttf").or_else(|| load_first(ANDROID_BOLD)),
            );
            #[cfg(not(target_os = "android"))]
            let (regular, medium, bold) = (
                bundled("Inter-500.ttf").or_else(|| load_first(Weight::Regular.host_paths())),
                bundled("Inter-600.ttf").or_else(|| load_first(Weight::Medium.host_paths())),
                bundled("Inter-700.ttf").or_else(|| load_first(Weight::Bold.host_paths())),
            );
            Fonts {
                regular,
                medium,
                bold,
                mulish_light: bundled("Mulish-Light.ttf"),
                mulish: bundled("Mulish-Medium.ttf"),
                changa: bundled("ChangaOne-Italic.ttf"),
            }
        })
    }

    fn font(&self, weight: Weight, family: Family) -> Option<&FontVec> {
        match family {
            Family::Interface => match weight {
                Weight::Regular => self.regular.as_ref(),
                Weight::Medium => self.medium.as_ref().or(self.regular.as_ref()),
                Weight::Bold => self
                    .bold
                    .as_ref()
                    .or(self.medium.as_ref())
                    .or(self.regular.as_ref()),
            },
            // Each ES-DE face ships one weight; weight falls back to the nearest
            // bundled face and finally to Inter so text is never lost.
            Family::MulishLight => self.mulish_light.as_ref().or(self.regular.as_ref()),
            Family::Mulish => self
                .mulish
                .as_ref()
                .or(self.mulish_light.as_ref())
                .or(self.regular.as_ref()),
            Family::Changa => self
                .changa
                .as_ref()
                .or(self.medium.as_ref())
                .or(self.regular.as_ref()),
        }
    }
}

/// Horizontal advance of `text`, including kerning.
pub fn measure(text: &str, size: f32, weight: Weight) -> f32 {
    measure_in(text, size, weight, Family::Interface)
}

/// Horizontal advance of `text` in a specific family.
pub fn measure_in(text: &str, size: f32, weight: Weight, family: Family) -> f32 {
    let Some(font) = Fonts::get().font(weight, family) else {
        return 0.0;
    };
    let scaled = font.as_scaled(PxScale::from(size));
    let mut width = 0.0;
    let mut prev = None;
    for ch in text.chars() {
        let id = scaled.glyph_id(ch);
        if let Some(p) = prev {
            width += scaled.kern(p, id);
        }
        width += scaled.h_advance(id);
        prev = Some(id);
    }
    width
}

/// Baseline-relative vertical extent used to centre text in a row.
pub fn ascent(size: f32, weight: Weight) -> f32 {
    let Some(font) = Fonts::get().font(weight, Family::Interface) else {
        return 0.0;
    };
    font.as_scaled(PxScale::from(size)).ascent()
}

fn build_path(
    text: &str,
    size: f32,
    weight: Weight,
    x: f32,
    baseline: f32,
    align: Align,
    family: Family,
) -> Option<tiny_skia::Path> {
    let font = Fonts::get().font(weight, family)?;
    let scaled = font.as_scaled(PxScale::from(size));
    let width = measure_in(text, size, weight, family);
    let mut pen_x = match align {
        Align::Left => x,
        Align::Center => x - width * 0.5,
        Align::Right => x - width,
    };
    let mut builder = PathBuilder::new();
    let mut prev = None;
    for ch in text.chars() {
        let id = scaled.glyph_id(ch);
        if let Some(p) = prev {
            pen_x += scaled.kern(p, id);
        }
        let advance = scaled.h_advance(id);
        if let Some(outline) = font.outline(id) {
            // Outline coordinates are font units (y-up); map them to pixels.
            let sf = size / font.units_per_em().unwrap_or(1000.0);
            let tx = |x: f32| pen_x + x * sf;
            let ty = |y: f32| baseline - y * sf;
            // Curves arrive as a flat list. A new contour begins wherever the next
            // curve does not start on the current point, so chain them instead of
            // starting a fresh subpath per segment (that yields zero-area glyphs).
            let mut current: Option<(f32, f32)> = None;
            let mut open = false;
            for curve in &outline.curves {
                use ab_glyph::OutlineCurve::*;
                let start = match curve {
                    Line(a, _) | Quad(a, _, _) | Cubic(a, _, _, _) => (a.x, a.y),
                };
                let starts_new = match current {
                    None => true,
                    Some(c) => (c.0 - start.0).abs() > 0.01 || (c.1 - start.1).abs() > 0.01,
                };
                if starts_new {
                    if open {
                        builder.close();
                    }
                    builder.move_to(tx(start.0), ty(start.1));
                    open = true;
                }
                match *curve {
                    Line(_, b) => {
                        if (b.x - start.0).abs() < 0.01 && (b.y - start.1).abs() < 0.01 {
                            // Degenerate closing segment emitted by the parser.
                            builder.close();
                            open = false;
                            current = None;
                            continue;
                        }
                        builder.line_to(tx(b.x), ty(b.y));
                        current = Some((b.x, b.y));
                    }
                    Quad(_, b, c) => {
                        builder.quad_to(tx(b.x), ty(b.y), tx(c.x), ty(c.y));
                        current = Some((c.x, c.y));
                    }
                    Cubic(_, b, c, d) => {
                        builder.cubic_to(tx(b.x), ty(b.y), tx(c.x), ty(c.y), tx(d.x), ty(d.y));
                        current = Some((d.x, d.y));
                    }
                }
            }
            if open {
                builder.close();
            }
        }
        pen_x += advance;
        prev = Some(id);
    }
    builder.finish()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    pixmap: &mut Pixmap,
    text: &str,
    x: f32,
    baseline: f32,
    size: f32,
    color: Color,
    weight: Weight,
    align: Align,
) {
    draw_in(
        pixmap,
        text,
        x,
        baseline,
        size,
        color,
        weight,
        align,
        Family::Interface,
    );
}

/// `draw` in a specific family.
#[allow(clippy::too_many_arguments)]
pub fn draw_in(
    pixmap: &mut Pixmap,
    text: &str,
    x: f32,
    baseline: f32,
    size: f32,
    color: Color,
    weight: Weight,
    align: Align,
    family: Family,
) {
    if text.is_empty() || size <= 0.0 {
        return;
    }
    let Some(path) = build_path(text, size, weight, x, baseline, align, family) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;
    pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
}

/// Trims `text` with an ellipsis until it fits `max_width`.
pub fn ellipsize(text: &str, max_width: f32, size: f32, weight: Weight) -> String {
    ellipsize_in(text, max_width, size, weight, Family::Interface)
}

/// `ellipsize` in a specific family.
pub fn ellipsize_in(text: &str, max_width: f32, size: f32, weight: Weight, family: Family) -> String {
    if measure_in(text, size, weight, family) <= max_width {
        return text.to_string();
    }
    let ellipsis = "\u{2026}";
    let mut out = String::new();
    for ch in text.chars() {
        let candidate = format!("{out}{ch}{ellipsis}");
        if measure_in(&candidate, size, weight, family) > max_width {
            break;
        }
        out.push(ch);
    }
    out.push_str(ellipsis);
    out
}

#[allow(clippy::too_many_arguments)]
pub fn draw_ellipsized(
    pixmap: &mut Pixmap,
    text: &str,
    x: f32,
    baseline: f32,
    size: f32,
    max_width: f32,
    color: Color,
    weight: Weight,
    align: Align,
) {
    let fitted = ellipsize(text, max_width, size, weight);
    draw(pixmap, &fitted, x, baseline, size, color, weight, align);
}

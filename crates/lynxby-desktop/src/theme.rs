//! Colours from the product's own design tokens (`resources/css/app.css`),
//! light and dark, converted to sRGB once so the window matches the web app.

use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{rgb, FontWeight, Rgba};

static DARK: AtomicBool = AtomicBool::new(false);

pub fn set_dark(dark: bool) {
    DARK.store(dark, Ordering::Relaxed);
}

pub fn is_dark() -> bool {
    DARK.load(Ordering::Relaxed)
}

fn pick(light: u32, dark: u32) -> Rgba {
    rgb(if is_dark() { dark } else { light })
}

pub fn surface() -> Rgba {
    pick(0xf2f8fa, 0x12303b)
}

pub fn surface_raised() -> Rgba {
    pick(0xffffff, 0x173a46)
}

pub fn surface_sunken() -> Rgba {
    pick(0xe7f3f7, 0x0d252e)
}

pub fn border() -> Rgba {
    pick(0xcfe4ec, 0x2b4a55)
}

pub fn border_strong() -> Rgba {
    rgb(0x6d90a0)
}

pub fn text() -> Rgba {
    pick(0x12303b, 0xeef7fa)
}

pub fn text_muted() -> Rgba {
    pick(0x3a5964, 0xbfe3f2)
}

pub fn text_subtle() -> Rgba {
    pick(0x52707d, 0xa8ccd9)
}

/// The primary of the Lynxby white-label preset (`Theme::PRESETS`), which is
/// what the web shell paints its bar and buttons with in both themes.
pub fn primary() -> Rgba {
    rgb(0x2f5fd0)
}

pub fn primary_hover() -> Rgba {
    rgb(0x2852b3)
}

pub fn primary_foreground() -> Rgba {
    rgb(0xffffff)
}

/// Primary as text: the preset's blue is too dark to read on petrol.
pub fn link() -> Rgba {
    pick(0x2f5fd0, 0xbfe3f2)
}

/// The lynx mark's outline and inner shape: `currentColor` and
/// `--brand-inner`, so the two-tone mark follows the theme.
pub fn brand_outline() -> Rgba {
    pick(0x12303b, 0xbfe3f2)
}

pub fn brand_inner() -> Rgba {
    pick(0xbfe3f2, 0x12303b)
}

pub fn accent_foreground() -> Rgba {
    pick(0xae4a1b, 0xffc9a6)
}

pub fn danger() -> Rgba {
    pick(0xb83a34, 0xf09a93)
}

pub fn danger_surface() -> Rgba {
    pick(0xfbe5e3, 0x3c1d1b)
}

pub fn success() -> Rgba {
    pick(0x2b775d, 0x7fcaae)
}

pub const SEMIBOLD: FontWeight = FontWeight::SEMIBOLD;

/// The heading face, `--font-display` on the web.
pub const DISPLAY: &str = "Outfit";

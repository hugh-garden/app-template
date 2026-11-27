//! Every colour, size and weight. Dark is Herdr's graphite, light is its
//! paper. See docs/design/look.md. Ratios are against `surface` unless noted.
#![allow(clippy::unreadable_literal, reason = "hex colours read as written")]

use gpui::{App, FontWeight, Hsla, Pixels, Rgba, WindowAppearance, px};

// Herdr's defaults
pub const FONT: &str = "Geist";
pub const MONO: &str = "JetBrains Mono";

pub const LABEL: FontWeight = FontWeight(300.);
pub const TEXT: FontWeight = FontWeight(400.);
pub const MEDIUM: FontWeight = FontWeight(500.);
#[allow(dead_code, reason = "for apps built from the template")]
pub const STRONG: FontWeight = FontWeight(600.);

pub const XS: Pixels = px(11.5);
pub const SM: Pixels = px(13.);
pub const MD: Pixels = px(15.);
pub const XL: Pixels = px(26.);

pub const GAP: Pixels = px(2.);
pub const RADIUS: Pixels = px(2.);
pub const ROW: Pixels = px(40.);
pub const MAIN_WIDTH: Pixels = px(720.);

// panels, after Zed
pub const BAR: Pixels = px(34.);
pub const LIST_ROW: Pixels = px(28.);
pub const STATUS: Pixels = px(26.);
pub const LEFT_WIDTH: Pixels = px(220.);

#[allow(clippy::cast_precision_loss, reason = "8-bit channel")]
const fn channel(hex: u32, shift: u32) -> f32 {
    ((hex >> shift) & 0xff) as f32 / 255.0
}

/// `rgb()` isn't const in this gpui.
const fn rgb(hex: u32) -> Rgba {
    Rgba {
        r: channel(hex, 16),
        g: channel(hex, 8),
        b: channel(hex, 0),
        a: 1.0,
    }
}

/// Surfaces and text, plus colours that each carry one meaning.
#[allow(dead_code, reason = "the example uses only some colours")]
#[derive(Clone, Copy)]
pub struct Palette {
    /// Centre pane; Herdr's canvas.
    pub page: Rgba,
    /// Side panels, tab bar and status bar; Herdr's chrome.
    pub chrome: Rgba,
    /// Rows and tiles in the pane; Herdr's background.
    pub surface: Rgba,
    pub surface_hover: Rgba,
    pub surface_raised: Rgba,
    pub border: Rgba,
    pub border_strong: Rgba,
    pub text: Rgba,
    pub text_2: Rgba,
    pub text_3: Rgba,
    /// Shown but not saved, and the one button that saves it.
    pub accent: Rgba,
    pub accent_soft: Rgba,
    pub on_accent: Rgba,
    /// A data highlight, such as a value worth spotting first.
    pub signal: Rgba,
    pub signal_off: Rgba,
    pub danger: Rgba,
}

/// Herdr's graphite.
pub const DARK: Palette = Palette {
    page: rgb(0x131518),
    chrome: rgb(0x101114),
    surface: rgb(0x17191d),
    surface_hover: rgb(0x242629),
    surface_raised: rgb(0x2c2e31),
    border: rgb(0x26272a),
    border_strong: rgb(0x38393d),
    text: rgb(0xeeeeef),   // 15.2:1, chrome 16.3:1
    text_2: rgb(0xd2d4d9), // 11.9:1, chrome 12.7:1
    text_3: rgb(0x98999b), // 6.2:1, chrome 6.6:1
    accent: rgb(0x96b2d7), // 4.5:1 on accent_soft
    accent_soft: rgb(0x394454),
    on_accent: rgb(0x17191d), // 8.1:1 on accent
    signal: rgb(0xd97757),    // graphic, 5.6:1, chrome 6.1:1
    signal_off: rgb(0x2c2e31),
    danger: rgb(0xf0705f), // 6.0:1, chrome 6.5:1
};

/// Herdr's paper.
pub const LIGHT: Palette = Palette {
    page: rgb(0xfafaf9),
    chrome: rgb(0xf1f1ee),
    surface: rgb(0xffffff),
    surface_hover: rgb(0xf3f3f3),
    surface_raised: rgb(0xe0e0dd),
    border: rgb(0xdbdbd9),
    border_strong: rgb(0xd3d3d0),
    text: rgb(0x1b1b1e),   // 17.2:1, chrome 15.2:1
    text_2: rgb(0x4b4b4e), // 8.7:1, chrome 7.7:1
    text_3: rgb(0x69696b), // 5.5:1, chrome 4.8:1
    accent: rgb(0x1f62d0), // 4.8:1 on accent_soft
    accent_soft: rgb(0xe6edfb),
    on_accent: rgb(0xffffff), // 5.7:1 on accent
    signal: rgb(0xc4623f),    // graphic, 4.1:1, chrome 3.6:1
    signal_off: rgb(0xe0e0dd),
    danger: rgb(0xc73c2c), // 5.1:1, chrome 4.5:1; darker than Herdr's c93c2c
};

pub fn palette(appearance: WindowAppearance) -> Palette {
    match appearance {
        WindowAppearance::Light | WindowAppearance::VibrantLight => LIGHT,
        WindowAppearance::Dark | WindowAppearance::VibrantDark => DARK,
    }
}

fn hsla(c: Rgba) -> Hsla {
    c.into()
}

/// Points gpui-component's inputs and dividers at the same colours.
pub fn apply_to_components(p: &Palette, cx: &mut App) {
    let theme = gpui_component::Theme::global_mut(cx);
    theme.font_family = FONT.into();
    theme.font_size = MD;
    theme.mono_font_family = MONO.into();
    theme.radius = RADIUS;
    theme.radius_lg = RADIUS;
    theme.shadow = false;
    let c = &mut theme.colors;
    c.background = hsla(p.surface);
    c.foreground = hsla(p.text);
    c.muted_foreground = hsla(p.text_3);
    c.border = hsla(p.border);
    c.input = hsla(p.border);
    c.ring = hsla(p.border_strong);
    c.caret = hsla(p.text);
    c.selection = hsla(p.border_strong);
    c.primary = hsla(p.accent);
}

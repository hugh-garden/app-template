//! Text roles; weight separates the app's labels from the user's words.

use gpui::{Div, IntoElement, ParentElement, Rgba, Styled, div};

use crate::theme::{self, Palette};

/// App's own small text: headings over sections, counts, times.
pub fn label(text: impl IntoElement, p: &Palette) -> Div {
    div()
        .text_size(theme::SM)
        .font_weight(theme::LABEL)
        .text_color(p.text_2)
        .child(text)
}

pub fn faint(text: impl IntoElement, p: &Palette) -> Div {
    label(text, p).text_color(p.text_3)
}

/// Figures, keys and timestamps.
pub fn mono(text: impl IntoElement, color: Rgba) -> Div {
    div().font_family(theme::MONO).text_color(color).child(text)
}

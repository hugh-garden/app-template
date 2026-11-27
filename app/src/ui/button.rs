//! One filled style for the action that saves; everything else is quieter.

use gpui::prelude::FluentBuilder;
use gpui::{ElementId, InteractiveElement, ParentElement, Stateful, Styled, div, px};

use crate::theme::{self, Palette};

#[allow(dead_code, reason = "the example has nothing pending")]
#[derive(Clone, Copy)]
pub enum Kind {
    /// Saves something not saved yet.
    Accent,
    Plain,
    Quiet,
}

pub fn button(
    id: impl Into<ElementId>,
    text: &'static str,
    key: Option<&'static str>,
    kind: Kind,
    p: &Palette,
) -> Stateful<gpui::Div> {
    let (bg, fg, hover, hover_fg) = match kind {
        Kind::Accent => (Some(p.accent), p.on_accent, p.accent, p.on_accent),
        Kind::Plain => (Some(p.surface_raised), p.text, p.border, p.text),
        Kind::Quiet => (None, p.text_2, p.surface_hover, p.text),
    };
    div()
        .id(id)
        .flex()
        .items_center()
        .gap_2()
        .h(px(32.))
        .px_3()
        .rounded(theme::RADIUS)
        .text_size(theme::SM)
        .font_weight(theme::MEDIUM)
        .text_color(fg)
        .when_some(bg, gpui::Styled::bg)
        .cursor_pointer()
        .hover(move |s| s.bg(hover).text_color(hover_fg))
        .child(text)
        .when_some(key, |d, key| {
            d.child(
                div()
                    .font_family(theme::MONO)
                    .text_size(theme::XS)
                    .opacity(0.7)
                    .child(key),
            )
        })
}

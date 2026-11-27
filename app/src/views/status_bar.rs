//! Bottom strip: what the sampler is doing, and the last error.

use gpui::{IntoElement, ParentElement, Styled, div};

use crate::logic::format;
use crate::state::Workspace;
use crate::theme;
use crate::ui::text::mono;

pub fn render(app: &Workspace) -> impl IntoElement {
    let p = app.palette;
    let s = &app.settings;
    let last = app.latest().map(|l| {
        div()
            .flex()
            .gap_1()
            .child("last")
            .child(mono(format::time(l.taken_at), p.text_2))
    });
    let error = app
        .error
        .clone()
        .map(|e| div().text_color(p.danger).child(e));
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_between()
        .h(theme::STATUS)
        .px_3()
        .bg(p.chrome)
        .border_t_1()
        .border_color(p.border)
        .text_size(theme::XS)
        .text_color(p.text_3)
        .child(
            div()
                .flex()
                .gap_4()
                .child(format!(
                    "Sampling every {}",
                    format::interval(s.sample_interval_secs)
                ))
                .children(last)
                .children(error),
        )
        .child(format!(
            "Kept for {}",
            format::plural(s.retention_days, "day", "days")
        ))
}

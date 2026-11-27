//! Latest load and the recent samples, newest first.

use app_template_core::api::Sample;
use gpui::{
    AnyElement, ClickEvent, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::logic::format;
use crate::state::Workspace;
use crate::theme::{self, Palette};
use crate::ui::text::{faint, label, mono};

fn tile(name: &'static str, value: String, p: &Palette) -> AnyElement {
    div()
        .flex_1()
        .min_w(px(120.))
        .flex()
        .flex_col()
        .gap_1()
        .px_4()
        .py_3()
        .bg(p.surface)
        .child(div().text_size(theme::XS).text_color(p.text_3).child(name))
        .child(
            mono(value, p.text)
                .text_size(theme::XL)
                .font_weight(theme::LABEL),
        )
        .into_any_element()
}

fn row(s: &Sample, p: &Palette, cx: &mut Context<Workspace>) -> impl IntoElement {
    let id = s.id;
    let cell = |v: f64| {
        mono(format::load(v), p.text)
            .w(px(72.))
            .flex()
            .justify_end()
    };
    div()
        .flex()
        .items_center()
        .gap_4()
        .h(theme::LIST_ROW)
        .px_4()
        .bg(p.surface)
        .text_size(theme::SM)
        .child(mono(format::time(s.taken_at), p.text_2).flex_1())
        .child(cell(s.one))
        .child(cell(s.five))
        .child(cell(s.fifteen))
        .child(
            div()
                .id(("delete", u64::try_from(id).unwrap_or_default()))
                .w(px(24.))
                .flex()
                .justify_center()
                .text_color(p.text_3)
                .cursor_pointer()
                .hover(|st| st.text_color(p.text))
                .on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.delete_sample(id, cx)),
                )
                .child("×"),
        )
}

pub fn render(app: &Workspace, cx: &mut Context<Workspace>) -> impl IntoElement {
    let p = app.palette;
    let latest = app.latest();
    let value = |f: fn(&Sample) -> f64| latest.map_or_else(|| "n/a".into(), |s| format::load(f(s)));
    let rows: Vec<_> = app
        .samples
        .iter()
        .map(|s| row(s, &p, cx).into_any_element())
        .collect();
    let header = div()
        .flex()
        .gap_4()
        .px_4()
        .pb_1()
        .text_size(theme::XS)
        .text_color(p.text_3)
        .child(div().flex_1().child("Time"))
        .children(
            ["1 min", "5 min", "15 min"].map(|h| div().w(px(72.)).flex().justify_end().child(h)),
        )
        .child(div().w(px(24.)));
    div()
        .flex()
        .flex_col()
        .gap_8()
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(theme::GAP)
                .child(tile("1 minute", value(|s| s.one), &p))
                .child(tile("5 minutes", value(|s| s.five), &p))
                .child(tile("15 minutes", value(|s| s.fifteen), &p)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(theme::GAP)
                .child(div().pb_2().child(label("Recent samples", &p)))
                .child(header)
                .children(rows)
                .children(
                    app.samples
                        .is_empty()
                        .then(|| faint("Waiting for the first sample.", &p)),
                ),
        )
}

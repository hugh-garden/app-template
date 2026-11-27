use gpui::{
    ClickEvent, Context, Div, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::logic::format;
use crate::state::Workspace;
use crate::theme::{self, Palette};
use crate::ui::button::{Kind, button};
use crate::ui::text::{faint, label, mono};

fn section(name: &'static str, p: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(theme::GAP)
        .child(div().pb_2().child(label(name, p)))
}

fn row(name: &'static str, p: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .min_h(theme::ROW)
        .px_4()
        .bg(p.surface)
        .child(div().font_weight(theme::TEXT).child(name))
}

/// − value + for a setting that moves through presets.
fn stepper(
    id: &'static str,
    name: &'static str,
    value: String,
    on_step: fn(&mut Workspace, bool, &mut Context<Workspace>),
    p: &Palette,
    cx: &mut Context<Workspace>,
) -> impl IntoElement {
    let side = |text: &'static str, up: bool, cx: &mut Context<Workspace>| {
        button((id, usize::from(up)), text, None, Kind::Quiet, p)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| on_step(this, up, cx)))
    };
    row(name, p).child(
        div()
            .flex()
            .items_center()
            .gap_1()
            .child(side("−", false, cx))
            .child(mono(value, p.text).w(px(56.)).flex().justify_center())
            .child(side("+", true, cx)),
    )
}

pub fn render(app: &Workspace, cx: &mut Context<Workspace>) -> impl IntoElement {
    let p = app.palette;
    let s = &app.settings;
    let on = s.launch_on_login;
    let clear_text = if app.confirm_clear {
        "Click again to delete every sample"
    } else {
        "Delete all samples"
    };
    div()
        .flex()
        .flex_col()
        .gap_8()
        .child(
            section("Sampling", &p)
                .child(stepper(
                    "interval",
                    "Take a sample every",
                    format::interval(s.sample_interval_secs),
                    Workspace::step_interval,
                    &p,
                    cx,
                ))
                .child(stepper(
                    "retention",
                    "Keep samples for",
                    format::plural(s.retention_days, "day", "days"),
                    Workspace::step_retention,
                    &p,
                    cx,
                )),
        )
        .child(
            section("Startup", &p).child(
                row("Open when you log in", &p)
                    .id("autostart")
                    .cursor_pointer()
                    .hover(|st| st.bg(p.surface_hover))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_autostart(cx)))
                    .child(
                        div()
                            .text_size(theme::SM)
                            .text_color(if on { p.text } else { p.text_3 })
                            .child(if on { "on" } else { "off" }),
                    ),
            ),
        )
        .child(
            section("Data", &p)
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            button("export", "Export CSV", None, Kind::Plain, &p).on_click(
                                cx.listener(|this, _: &ClickEvent, window, cx| {
                                    this.export_csv(window, cx);
                                }),
                            ),
                        )
                        .child(button("clear", clear_text, None, Kind::Quiet, &p).on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| this.clear_samples(cx)),
                        )),
                )
                .children(app.notice.clone().map(|n| div().pt_2().child(faint(n, &p)))),
        )
}

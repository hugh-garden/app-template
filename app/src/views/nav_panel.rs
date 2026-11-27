//! Left panel: the app's views, with the latest reading under them.

use gpui::prelude::FluentBuilder;
use gpui::{
    ClickEvent, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div,
};

use crate::logic::format;
use crate::state::{Route, Workspace};
use crate::theme;
use crate::ui::text::mono;

pub fn render(app: &Workspace, cx: &mut Context<Workspace>) -> impl IntoElement {
    let p = app.palette;
    let rows = Route::ALL.map(|route| {
        let selected = app.route == route;
        div()
            .id(route.title())
            .flex()
            .items_center()
            .h(theme::LIST_ROW)
            .px_3()
            .text_size(theme::SM)
            .font_weight(theme::TEXT)
            .cursor_pointer()
            .when(selected, |d| d.bg(p.surface_raised))
            .hover(|s| s.bg(p.surface_hover))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.go(route, window, cx);
            }))
            .child(route.title())
    });
    let latest = app.latest().map(|s| {
        div()
            .flex()
            .items_center()
            .justify_between()
            .px_3()
            .py_2()
            .border_t_1()
            .border_color(p.border)
            .text_size(theme::XS)
            .text_color(p.text_3)
            .child("Load now")
            .child(mono(format::load(s.one), p.text).text_size(theme::SM))
    });
    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(p.chrome)
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .h(theme::BAR)
                .px_3()
                .border_b_1()
                .border_color(p.border)
                .text_size(theme::SM)
                .font_weight(theme::MEDIUM)
                .child(crate::APP_NAME),
        )
        .child(div().flex_1().py_1().children(rows))
        .children(latest)
}

//! Tab bar over the centre pane; the first tab is pinned.

use gpui::prelude::FluentBuilder;
use gpui::{
    ClickEvent, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use crate::state::{Route, Workspace};
use crate::theme;

fn key(route: Route) -> usize {
    Route::ALL
        .iter()
        .position(|r| *r == route)
        .unwrap_or_default()
}

pub fn render(app: &Workspace, cx: &mut Context<Workspace>) -> impl IntoElement {
    let p = app.palette;
    let tabs = app.tabs.iter().map(|&route| {
        let active = route == app.route;
        div()
            .id(("tab", key(route)))
            .group("tab")
            .flex_none()
            .max_w(px(220.))
            .h_full()
            .flex()
            .items_center()
            .gap_2()
            .pl_4()
            .pr(if route == Route::Overview {
                px(16.)
            } else {
                px(8.)
            })
            .border_r_1()
            .border_color(p.border)
            .text_size(theme::SM)
            .font_weight(if active { theme::MEDIUM } else { theme::LABEL })
            .text_color(if active { p.text } else { p.text_2 })
            // active tab joins the pane below it
            .bg(if active { p.page } else { p.chrome })
            .cursor_pointer()
            .when(!active, |d| d.hover(|s| s.bg(p.surface_hover)))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.go(route, window, cx);
            }))
            .child(div().truncate().child(route.title()))
            .when(route != Route::Overview, |d| {
                d.child(
                    div()
                        .id(("close", key(route)))
                        .size(px(18.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(theme::RADIUS)
                        .text_color(p.text_3)
                        .invisible()
                        .when(active, gpui::Styled::visible)
                        .group_hover("tab", gpui::Styled::visible)
                        .hover(|s| s.bg(p.surface_raised).text_color(p.text))
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            cx.stop_propagation();
                            this.close_tab(route, window, cx);
                        }))
                        .child("×"),
                )
            })
    });
    div()
        .flex_none()
        .flex()
        .h(theme::BAR)
        .bg(p.chrome)
        .border_b_1()
        .border_color(p.border)
        .children(tabs)
}

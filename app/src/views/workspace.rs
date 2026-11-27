//! Left panel | tabs and pane, over a status bar. Add a right panel by
//! appending another `resizable_panel()`; see docs/design/layout.md.

use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
    Styled, Window, div, px,
};
use gpui_component::resizable::{h_resizable, resizable_panel};

use crate::state::{Route, Workspace};
use crate::theme;
use crate::views::{nav_panel, overview, settings, status_bar, tabs};

impl Render for Workspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let page = match self.route {
            Route::Overview => overview::render(self, cx).into_any_element(),
            Route::Settings => settings::render(self, cx).into_any_element(),
        };
        let centre = div()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.page)
            .child(tabs::render(self, cx))
            .child(
                div()
                    .id("pane")
                    .flex_1()
                    .overflow_y_scroll()
                    .child(div().max_w(theme::MAIN_WIDTH).px_8().py_6().child(page)),
            );
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.page)
            .text_color(p.text)
            .font_family(theme::FONT)
            .text_size(theme::MD)
            .font_weight(theme::TEXT)
            .track_focus(&self.focus)
            .child(
                div().flex_1().min_h_0().child(
                    h_resizable("workspace")
                        .child(
                            resizable_panel()
                                .size(theme::LEFT_WIDTH)
                                .size_range(px(160.)..px(360.))
                                .child(nav_panel::render(self, cx)),
                        )
                        .child(resizable_panel().child(centre)),
                ),
            )
            .child(status_bar::render(self))
    }
}

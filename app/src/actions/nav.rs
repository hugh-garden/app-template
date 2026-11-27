//! Tabs.

use gpui::{Context, Window};

use crate::state::{Route, Workspace};

impl Workspace {
    /// Opens `route` in a tab, or switches to its tab.
    pub fn go(&mut self, route: Route, window: &mut Window, cx: &mut Context<Self>) {
        if route != self.route {
            self.confirm_clear = false;
            self.notice = None;
        }
        if !self.tabs.contains(&route) {
            self.tabs.push(route);
        }
        self.route = route;
        window.focus(&self.focus, cx);
        self.reload(cx);
    }

    /// The first tab can't be closed.
    pub fn close_tab(&mut self, route: Route, window: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.tabs.iter().position(|r| *r == route) else {
            return;
        };
        if i == 0 {
            return;
        }
        self.tabs.remove(i);
        if self.route == route {
            let next = self.tabs[i.min(self.tabs.len() - 1)];
            self.go(next, window, cx);
        } else {
            cx.notify();
        }
    }
}

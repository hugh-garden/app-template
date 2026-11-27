//! Settings rows.

use app_template_core::api::Settings;
use gpui::Context;

use crate::logic::steps::{INTERVAL_SECS, RETENTION_DAYS, step};
use crate::state::Workspace;

impl Workspace {
    fn change(&mut self, f: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        let mut s = self.settings.clone();
        f(&mut s);
        self.done(self.svc.save_settings(s), cx);
    }

    pub fn step_interval(&mut self, up: bool, cx: &mut Context<Self>) {
        self.change(
            |s| s.sample_interval_secs = step(&INTERVAL_SECS, s.sample_interval_secs, up),
            cx,
        );
    }

    pub fn step_retention(&mut self, up: bool, cx: &mut Context<Self>) {
        self.change(
            |s| s.retention_days = step(&RETENTION_DAYS, s.retention_days, up),
            cx,
        );
    }

    pub fn toggle_autostart(&mut self, cx: &mut Context<Self>) {
        let on = !self.settings.launch_on_login;
        match crate::autostart::set(on) {
            Ok(()) => self.reload(cx),
            Err(e) => {
                self.error = Some(format!("couldn't change launch on login: {e}"));
                cx.notify();
            }
        }
    }
}

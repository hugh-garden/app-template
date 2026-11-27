//! What clicks do.

mod data;
mod nav;
mod settings;

use app_template_core::error::Result;
use gpui::Context;

use crate::state::Workspace;

impl Workspace {
    /// Reports the error, or reloads.
    fn done<T>(&mut self, result: Result<T>, cx: &mut Context<Self>) -> Option<T> {
        match result {
            Ok(v) => {
                self.reload(cx);
                Some(v)
            }
            Err(e) => {
                self.error = Some(e.to_string());
                cx.notify();
                None
            }
        }
    }
}

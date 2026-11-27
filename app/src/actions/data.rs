//! Deleting, clearing and exporting samples.

use std::path::PathBuf;

use gpui::{Context, Window};

use crate::logic::format;
use crate::state::Workspace;

impl Workspace {
    pub fn delete_sample(&mut self, id: i64, cx: &mut Context<Self>) {
        self.done(self.svc.delete_sample(id), cx);
    }

    /// Needs two clicks.
    pub fn clear_samples(&mut self, cx: &mut Context<Self>) {
        if !self.confirm_clear {
            self.confirm_clear = true;
            cx.notify();
            return;
        }
        self.confirm_clear = false;
        if let Some(n) = self.done(self.svc.clear_samples(), cx) {
            self.notice = Some(format!(
                "Deleted {}",
                format::plural(n as u64, "sample", "samples")
            ));
        }
    }

    /// Asks where to save, then writes every sample as CSV.
    pub fn export_csv(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let home = std::env::var_os("HOME").map_or_else(PathBuf::new, PathBuf::from);
        let name = format!("{}-samples.csv", env!("CARGO_PKG_NAME"));
        let picked = cx.prompt_for_new_path(&home, Some(&name));
        let svc = self.svc.clone();
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(path))) = picked.await else {
                return;
            };
            let result = cx
                .background_executor()
                .spawn(async move { svc.export_csv(&path).map(|()| path) })
                .await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(path) => this.notice = Some(format!("Saved {}", path.display())),
                    Err(e) => this.error = Some(e.to_string()),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

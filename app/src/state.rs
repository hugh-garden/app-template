//! Everything the window shows, loaded from `Service`.

use app_template_core::api::{Sample, Settings};
use app_template_core::service::Service;
use gpui::{Context, FocusHandle, Subscription, Task, Window};

use crate::theme::{self, Palette};

/// Rows kept in memory for the Overview table.
pub const SHOWN: usize = 200;

/// What a tab shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Overview,
    Settings,
}

impl Route {
    pub const ALL: [Route; 2] = [Route::Overview, Route::Settings];

    pub fn title(self) -> &'static str {
        match self {
            Route::Overview => "Overview",
            Route::Settings => "Settings",
        }
    }
}

pub struct Workspace {
    pub svc: Service,
    pub palette: Palette,
    pub route: Route,
    /// Open tabs; Overview is always first.
    pub tabs: Vec<Route>,
    /// Newest first.
    pub samples: Vec<Sample>,
    pub settings: Settings,
    pub error: Option<String>,
    /// Result of the last export or clear.
    pub notice: Option<String>,
    /// Clear was clicked once.
    pub confirm_clear: bool,
    pub focus: FocusHandle,
    _subs: Vec<Subscription>,
    _live: Task<()>,
}

impl Workspace {
    /// `live` delivers each sample the sampler thread records.
    pub fn new(
        svc: Service,
        live: async_channel::Receiver<Sample>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let subs = vec![
            cx.observe_window_appearance(window, |this, window, cx| {
                this.palette = theme::palette(window.appearance());
                theme::apply_to_components(&this.palette, cx);
                cx.notify();
            }),
            cx.on_app_quit(|this, _| {
                this.svc.shutdown();
                async {}
            }),
        ];
        let live = cx.spawn(async move |this, cx| {
            while let Ok(sample) = live.recv().await {
                if this
                    .update(cx, |this, cx| this.on_sample(sample, cx))
                    .is_err()
                {
                    break;
                }
            }
        });

        let palette = theme::palette(window.appearance());
        theme::apply_to_components(&palette, cx);
        let mut this = Self {
            svc,
            palette,
            route: Route::Overview,
            tabs: vec![Route::Overview],
            samples: vec![],
            settings: Settings::default(),
            error: None,
            notice: None,
            confirm_clear: false,
            focus: cx.focus_handle(),
            _subs: subs,
            _live: live,
        };
        this.reload(cx);
        this
    }

    pub fn latest(&self) -> Option<&Sample> {
        self.samples.first()
    }

    /// Local SQLite reads; quick enough for the UI thread.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        let result = (|| {
            self.settings = self.svc.settings()?;
            // the OS entry wins; it may have been removed by hand
            self.settings.launch_on_login = crate::autostart::is_enabled();
            #[allow(clippy::cast_possible_truncation, reason = "SHOWN is small")]
            let limit = SHOWN as u32;
            self.samples = self.svc.recent_samples(limit)?;
            Ok::<_, app_template_core::error::Error>(())
        })();
        self.error = result.err().map(|e| e.to_string());
        cx.notify();
    }

    fn on_sample(&mut self, sample: Sample, cx: &mut Context<Self>) {
        self.samples.insert(0, sample);
        self.samples.truncate(SHOWN);
        cx.notify();
    }
}

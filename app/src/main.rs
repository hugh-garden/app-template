//! App Template: system load, sampled in the background.

mod actions;
mod autostart;
mod fonts;
mod logic;
mod state;
mod theme;
mod ui;
mod views;

use app_template_core::service::Service;
use gpui::{App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use gpui_component::Root;

use crate::state::Workspace;

/// What users see; `scripts/new-app.sh` rewrites it.
pub const APP_NAME: &str = "App Template";

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    let (tx, rx) = async_channel::unbounded();
    let svc = match Service::start(move |sample| {
        // the window may be gone already during shutdown
        let _ = tx.try_send(sample.clone());
    }) {
        Ok(svc) => svc,
        Err(err) => {
            eprintln!("couldn't start: {err}");
            std::process::exit(1);
        }
    };
    gpui_kit::application().run(move |cx: &mut App| {
        gpui_component::init(cx);
        fonts::load(cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1100.), px(760.)),
                cx,
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some(APP_NAME.into()),
                ..Default::default()
            }),
            // matches StartupWMClass in the desktop entry
            app_id: Some(env!("CARGO_PKG_NAME").into()),
            ..Default::default()
        };
        let opened = cx.open_window(options, |window, cx| {
            let view = cx.new(|cx| Workspace::new(svc, rx, window, cx));
            let focus = view.read(cx).focus.clone();
            window.focus(&focus, cx);
            cx.new(|cx| Root::new(view, window, cx))
        });
        if let Err(err) = opened {
            eprintln!("couldn't open a window: {err}");
            cx.quit();
        }
        cx.activate(true);
    });
}

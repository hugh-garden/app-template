//! Bundled so text looks the same on every machine.

use std::borrow::Cow;

use gpui::App;

const FILES: [&[u8]; 6] = [
    include_bytes!("../../assets/fonts/geist-300.ttf"),
    include_bytes!("../../assets/fonts/geist-400.ttf"),
    include_bytes!("../../assets/fonts/geist-500.ttf"),
    include_bytes!("../../assets/fonts/geist-600.ttf"),
    include_bytes!("../../assets/fonts/jetbrains-mono-300.ttf"),
    include_bytes!("../../assets/fonts/jetbrains-mono-400.ttf"),
];

pub fn load(cx: &App) {
    let fonts = FILES.iter().map(|f| Cow::Borrowed(*f)).collect();
    if let Err(err) = cx.text_system().add_fonts(fonts) {
        eprintln!("couldn't load bundled fonts: {err}");
    }
}

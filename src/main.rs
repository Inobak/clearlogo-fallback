mod api;
#[cfg(feature = "gui")]
mod gui;
#[cfg(feature = "gui")]
mod icons;
mod server;
mod web;

pub const LANG_NAMES: &[(&str, &str)] = &[
    ("fr", "French"), ("en", "English"), ("de", "German"), ("es", "Spanish"), ("it", "Italian"),
    ("pt", "Portuguese"), ("nl", "Dutch"), ("ja", "Japanese"), ("ko", "Korean"), ("zh", "Chinese"),
    ("ru", "Russian"), ("pl", "Polish"), ("sv", "Swedish"), ("tr", "Turkish"), ("ar", "Arabic"),
];

fn main() {
    let server = std::env::args().any(|a| a == "--server") || std::env::var("CLEARLOGO_SERVER").is_ok();
    #[cfg(feature = "gui")]
    if !server {
        if let Err(e) = gui::run() {
            eprintln!("{e}");
        }
        return;
    }
    let _ = server;
    server::run();
}

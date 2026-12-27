//! aaai-gui — GUI entry point (iced + snora).
//!
//! i18n is initialised here with rust-i18n. The application reads the system
//! locale and falls back to English.

mod app;
mod contrast_check;
mod design_tokens;
mod error;
mod i18n;
mod layout_check;
mod style;
mod target_size_check;
mod theme;
mod util;
mod views;
use rust_i18n::t;

// Initialise rust-i18n. Locale files live in `locales/`.
rust_i18n::i18n!("locales", fallback = "en");

fn main() -> iced::Result {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    // Detect system locale (default to Japanese as the primary locale).
    let locale = detect_locale();
    rust_i18n::set_locale(&locale);

    iced::application(
        // RFC 116 §S2 — seed the OS light/dark mode at startup; changes arrive
        // through the subscription.
        || {
            (
                app::App::default(),
                iced::Task::batch([
                    iced::system::theme().map(app::Message::SystemThemeChanged),
                    // RFC 110 — the size the window opened at; a resize
                    // arrives through the subscription.
                    iced::window::oldest()
                        .and_then(iced::window::size)
                        .map(app::Message::WindowResized),
                ]),
            )
        },
        app::App::update,
        app::App::view,
    )
    .subscription(app::App::subscription)
    // RFC 115 §S0 — open at 1280 x 720 rather than iced's 1024 x 768
    // default (iced_core 0.14 `window::Settings::default`). Nothing else
    // about the window is set here, deliberately.
    .window(iced::window::Settings {
        size: iced::Size::new(1280.0, 720.0),
        // RFC 115 §S2b E — the smallest window is a size the app works at.
        min_size: Some(app::panes::MIN_WINDOW),
        ..Default::default()
    })
    .title(|app: &app::App| {
        // RFC 042 — dynamic title: `aaai — {filename}{dirty?}` on Main screen.
        // RFC 058 — append `(N pending)` when Pending > 0.
        let base = t!("app.title").to_string();
        if matches!(app.screen, app::Screen::Main) {
            let fname: Option<&str> = if !app.definition_path.is_empty() {
                std::path::Path::new(&app.definition_path)
                    .file_name()
                    .and_then(|n| n.to_str())
            } else {
                None
            };
            let dirty = if app.dirty { " ●" } else { "" };
            let pending = app
                .audit_result
                .as_ref()
                .map(|r| r.summary.pending)
                .unwrap_or(0);
            let pending_str = if pending > 0 {
                format!(" ({pending} pending)")
            } else {
                String::new()
            };
            if let Some(name) = fname {
                return format!("{} — {}{}{}", base, name, dirty, pending_str);
            } else if app.dirty || pending > 0 {
                return format!("{}{}{}", base, dirty, pending_str);
            }
        }
        base
    })
    // RFC 116 §S2 — iced's chrome and aaai's tokens resolve the theme
    // choice through the same function, so they cannot disagree.
    .theme(|app: &app::App| design_tokens::iced_theme_for(&app.theme, app.os_mode))
    .run()
}

fn detect_locale() -> String {
    // Read LANG / LANGUAGE env vars; fall back to "en".
    let lang = std::env::var("LANG")
        .or_else(|_| std::env::var("LANGUAGE"))
        .unwrap_or_default();
    if lang.starts_with("ja") {
        "ja".to_string()
    } else {
        "en".to_string()
    }
}

//! i18n helper re-exports.
//!
//! Use `t!("key")` from `rust_i18n` directly in view code.
//! Locale switching is handled via `Message::SwitchLocale` → `rust_i18n::set_locale`.

pub const SUPPORTED_LOCALES: &[(&str, &str)] = &[("en", "English"), ("ja", "日本語")];

/// Held by every test that sets, or depends on, the process-wide locale
/// (`rust_i18n::set_locale` is global and `t!` has no per-call locale). The
/// layout harness (RFC 106 Unit A) switches between `en` and `ja` cell by
/// cell, so a test that sets the locale unannounced could turn a Japanese
/// cell English between building it and measuring it.
#[cfg(test)]
pub(crate) static LOCALE_OWNER: std::sync::Mutex<()> = std::sync::Mutex::new(());

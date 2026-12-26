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

/// The writing direction of the language in use: **the one place that
/// answers it** (RFC 115 §S2b step 6b, snora 0.74).
///
/// snora's controls, selects and notices each take the direction as their
/// last argument, because a disabled control's slash sits at the start of its
/// words and which edge that is depends on it. Most of our views hold only
/// the design tokens and not the `App`, and the locale is process-wide, so
/// this is a function of the locale and not a field. `en` and `ja` are both
/// left to right; a right-to-left language is added here and nowhere else.
pub(crate) fn layout_direction() -> snora::LayoutDirection {
    snora::LayoutDirection::Ltr
}

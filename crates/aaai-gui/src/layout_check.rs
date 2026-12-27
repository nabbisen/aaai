//! RFC 106 Unit A — the level-2 (headless) layout harness.
//!
//! The common test rules put each check at the cheapest level that can prove
//! it. "Is every label fully visible?" is a property of a *rendered tree*, not
//! of a real window, so it is checked here, in every cell of a matrix, on every
//! CI run — not by looking at a screenshot of one of them.
//!
//! # What a cell is
//!
//! One screen × language (`en`, `ja`) × preset (`light`, `dark`, `hc-light`,
//! `hc-dark`) × window (the enforced minimum, 1280 × 720) × text size (one value until
//! RFC 115 §S3). Each is built from explicit state — never the developer's
//! settings (gate S1; see `App::with_state`) — laid out by an
//! `iced_test::Simulator` on the software renderer, and read back as
//! `Text` and `Scrollable` targets. Screens are listed in
//! `tests/scenes.rs`; adding one is a variant there, and its cells exist from
//! then on.
//!
//! # What it asserts
//!
//! 1. **Every label is fully visible.** No text has zero width or height
//!    (`collapsed`: RFC 115 finding A), none is cut off (`clipped`), none lies
//!    outside the window (`outside-window`) — unless a scrollable's content
//!    holds it, in which case assertion 2 covers it.
//! 2. **Every scrollable's content is reachable.** Each overflowing
//!    scrollable is wheel-scrolled as far as it goes, and must reach the end
//!    on every axis it overflows (`unreachable`).
//!
//! # What it cannot see
//!
//! * It measures **bundled faces, not the user's**: Fira Sans for Latin and
//!   three subsets in `fonts/` for the rest, with every system font removed so
//!   no OS contributes a glyph (`tests/fonts.rs`). aaai itself uses the
//!   system's fonts, so absolute widths differ from a real window; the
//!   *structure* — a label squeezed to nothing by its parent — does not.
//!   Whether text *reads* well, in real fonts, is level 3: a capture.
//! * A widget given an explicit `Length::Fixed(0.0)` is not in the
//!   simulator's tree at all, so cannot be reported. Collapse caused by a
//!   parent's limits, which is what happens in practice, is reported.
//! * Hit area is not asserted here yet: aaai's buttons are not focusable
//!   targets until Unit B. `target_size_check` estimates it from source.
//! * A character the bundled faces cannot draw would be measured as a
//!   missing-glyph box. The harness therefore shapes every non-ASCII character
//!   in both locale files and in the source's literals, and **fails loudly**,
//!   naming them, if one has no glyph (`tests/fonts.rs`, §A4).
//!
//! # No known debt
//!
//! Every finding is a failure. RFC 115 §S2b emptied the list of known defects
//! that the matrix found on its first day (the Main screen at 800 × 550, A, H,
//! the Dashboard's cards): the window got an enforced minimum size, and the
//! matrix's smallest cell is that size (`app::panes::MIN_WINDOW`).
//!
//! # Running it
//!
//! `cargo test -p aaai-gui layout_check`. `.cargo/config.toml` selects the
//! software renderer (`ICED_TEST_BACKEND=tiny-skia`), so run the tests
//! through cargo. Developer dumps are `#[ignore]`d: `dump_one_cell`
//! (`CELL=<id>`, every text target's bounds) and the measurements of
//! `tests/minimum.rs` (the panes' and the window's minimums).
//!
//! Building a screen sets the process-wide `rust_i18n` locale, so every test
//! that builds one holds `LOCALE_OWNER` for as long as it needs it, and the
//! whole matrix runs inside a single test function.

#[cfg(test)]
mod tests;

//! RFC 106 Unit A — the level-2 layout harness. See [`super`] for what it
//! checks and what it cannot see.

mod debt;
mod fonts;
mod probe;
mod scenes;

use crate::app::{App, Message};
use iced::Size;
use iced_test::{Simulator, core::Settings};
use probe::{Finding, Kind};
use scenes::{Lang, Scene, TEXT_SIZES, THEMES, TextSize, WINDOWS};
use std::collections::BTreeSet;

/// `rust_i18n::set_locale` is process-wide and `t!` has no per-call locale, so
/// whoever builds a screen owns the locale for as long as they need it. Shared
/// with the one other test that sets it (`error::tests`).
use crate::i18n::LOCALE_OWNER;

// ── One cell ─────────────────────────────────────────────────────────────

/// A point in the matrix. `id()` is the cell's name everywhere: in failure
/// messages and in the known-debt list.
#[derive(Debug, Clone, Copy)]
struct Cell {
    scene: Scene,
    lang: Lang,
    theme: (&'static str, aaai::profile::prefs::Theme),
    window: (&'static str, Size),
    text: TextSize,
}

impl Cell {
    fn id(&self) -> String {
        format!(
            "{}/{}/{}/{}/{}",
            self.scene.name(),
            self.lang.code(),
            self.theme.0,
            self.window.0,
            self.text.name
        )
    }
}

fn all_cells() -> Vec<Cell> {
    let mut cells = Vec::new();
    for scene in Scene::ALL {
        for lang in Lang::ALL {
            for theme in THEMES {
                for window in WINDOWS {
                    for text in TEXT_SIZES {
                        cells.push(Cell {
                            scene,
                            lang,
                            theme,
                            window,
                            text,
                        });
                    }
                }
            }
        }
    }
    cells
}

fn simulator(app: &App, size: Size) -> Simulator<'_, Message> {
    Simulator::with_size(Settings::default(), size, app.view())
}

/// Render one cell and report everything wrong with it.
fn check_cell(cell: &Cell) -> Vec<Finding> {
    let mut app = cell.scene.build(cell.lang, cell.theme.1);
    (cell.text.apply)(&mut app);
    let size = cell.window.1;

    let mut sim = simulator(&app, size);
    let seen = probe::collect(&mut sim);
    drop(sim);

    let mut findings = probe::label_findings(&seen, size);

    // Assertion 2.
    findings.extend(probe::scroll_findings(|| simulator(&app, size), &seen));
    findings.sort();
    findings
}

/// Every finding of the whole matrix as `known_debt.txt` lines:
/// `cargo test -p aaai-gui layout_check -- --ignored --nocapture dump_debt_lines`.
/// This is how the file was first written; after that it only has lines
/// deleted (the ratchet), never regenerated.
#[test]
#[ignore = "a developer's dump, not a check"]
fn dump_debt_lines() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    ensure_tiny_skia();
    let found = found_keys();
    for line in debt::compress(&found, &theme_names()) {
        println!("{line}");
    }
    rust_i18n::set_locale("en");
}

fn theme_names() -> Vec<&'static str> {
    THEMES.iter().map(|t| t.0).collect()
}

/// What the screens show now, as ratchet keys.
fn found_keys() -> BTreeSet<debt::Key> {
    let mut out = BTreeSet::new();
    for cell in all_cells() {
        out.extend(debt::keys(&cell.id(), &check_cell(&cell)));
    }
    out
}

/// The headless renderer must be the software one; see `.cargo/config.toml`.
fn ensure_tiny_skia() {
    assert_eq!(
        std::env::var("ICED_TEST_BACKEND").as_deref(),
        Ok("tiny-skia"),
        "the layout harness needs ICED_TEST_BACKEND=tiny-skia, which `.cargo/config.toml` sets \
         for `cargo test`. Run the tests through cargo, not the test binary by hand."
    );
}

#[test]
#[ignore = "a developer's dump, not a check"]
fn dump_one_cell() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let want = std::env::var("CELL").expect("CELL=<cell id>");
    let cell = all_cells()
        .into_iter()
        .find(|c| c.id() == want)
        .expect("no such cell");
    let app = cell.scene.build(cell.lang, cell.theme.1);
    let mut sim = simulator(&app, cell.window.1);
    for s in probe::collect(&mut sim) {
        match &s.kind {
            Kind::Text(t) => println!(
                "T {:>7.1},{:>6.1} {:>7.1}x{:<6.1} vis={:?} {:?}",
                s.bounds.x,
                s.bounds.y,
                s.bounds.width,
                s.bounds.height,
                s.visible.map(|v| (v.width.round(), v.height.round())),
                t.chars().take(40).collect::<String>()
            ),
            Kind::Scrollable { content, offset } => println!(
                "S {:>7.1},{:>6.1} {:>7.1}x{:<6.1} content={:.0}x{:.0} off={:?}",
                s.bounds.x,
                s.bounds.y,
                s.bounds.width,
                s.bounds.height,
                content.width,
                content.height,
                offset
            ),
        }
    }
    rust_i18n::set_locale("en");
}

// ── The checks ───────────────────────────────────────────────────────────

const KNOWN_DEBT: &str = include_str!("known_debt.txt");

/// RFC 106 Unit A §A3 — every label fully visible and every scrollable's
/// content reachable, in every cell, against the known-debt list. A defect
/// not on the list fails; a listed defect that no longer occurs fails too.
#[test]
fn every_cell_matches_the_known_debt_and_nothing_else() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    ensure_tiny_skia();
    // Measure `ja` only with Japanese glyphs — or not at all (§A4).
    let fonts = fonts::japanese_fonts().unwrap_or_else(|e| panic!("{e}"));
    println!(
        "level-2 harness: Japanese measured with {} ({} characters)",
        fonts.families.join(", "),
        fonts.characters
    );

    let started = std::time::Instant::now();
    let found = found_keys();
    println!(
        "level-2 harness: {} cells in {:?}, {} findings on the known-debt list",
        all_cells().len(),
        started.elapsed(),
        found.len()
    );
    rust_i18n::set_locale("en");

    let ids: Vec<String> = all_cells().iter().map(Cell::id).collect();
    let rows = debt::parse(KNOWN_DEBT).unwrap_or_else(|e| panic!("known_debt.txt: {e}"));
    let listed = debt::expand(&rows, &ids).unwrap_or_else(|e| panic!("known_debt.txt: {e}"));
    if let Err(msg) = debt::ratchet(&found, &listed, &theme_names()) {
        panic!("{msg}");
    }
}

/// §A5 question 2 — the harness sees a label that is clipped. Independent of
/// the known-debt list: this is the screen RFC 115 finding A was found on, and
/// it must name `Open` and `×`, the recent project's buttons that get no width.
#[test]
fn the_long_path_screen_reports_the_two_collapsed_recent_project_buttons() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    ensure_tiny_skia();
    let cell = all_cells()
        .into_iter()
        .find(|c| c.id() == "opening-recent-long-path/en/light/1280x720/default")
        .expect("the finding-A cell exists");
    let found = check_cell(&cell);
    rust_i18n::set_locale("en");
    for label in ["Open", "×"] {
        assert!(
            found
                .iter()
                .any(|f| f.defect == probe::Defect::Collapsed && f.label == label),
            "expected `{label}` to be reported as collapsed; got {found:?}"
        );
    }
}

/// The matrix is what RFC 106 §A3 says it is, so a refactor cannot quietly
/// shrink it: eight screens, two languages, four presets, two window sizes,
/// and a text-size axis that is present (with one value, until RFC 115 §S3).
#[test]
fn the_matrix_has_every_axis_and_every_screen() {
    assert_eq!(Scene::ALL.len(), 8);
    assert_eq!(Lang::ALL.len(), 2);
    assert_eq!(THEMES.len(), 4);
    assert_eq!(WINDOWS.len(), 2);
    assert_eq!(
        all_cells().len(),
        Scene::ALL.len() * Lang::ALL.len() * THEMES.len() * WINDOWS.len() * TEXT_SIZES.len()
    );
    let ids: BTreeSet<String> = all_cells().iter().map(Cell::id).collect();
    assert_eq!(ids.len(), all_cells().len(), "cell ids must be unique");
    assert!(ids.contains("main-dashboard/ja/hc-dark/800x550/default"));
}

/// The CJK-font guard of §A4 is a real check: it reports a missing glyph box
/// as failure, using the same rule the harness applies. Run on a character no
/// font has, it must say so.
#[test]
fn a_character_no_font_can_draw_is_reported_missing() {
    assert!(fonts::missing_in(&['\u{10FFFD}']).contains(&'\u{10FFFD}'));
    assert!(fonts::missing_in(&['a']).is_empty());
}

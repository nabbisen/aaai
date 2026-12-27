//! RFC 106 Unit A — the level-2 layout harness. See [`super`] for what it
//! checks and what it cannot see.

mod fonts;
mod keyboard;
mod minimum;
mod modal;
mod probe;
mod scenes;
mod session;
mod toast;
mod words;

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
/// messages.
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
    check_cell_with_panes(cell, None)
}

/// [`check_cell`], with the three panes laid out at exactly these widths
/// instead of where the app puts them (`minimum.rs` measures a pane's smallest
/// width this way).
fn check_cell_with_panes(cell: &Cell, panes: Option<[f32; 3]>) -> Vec<Finding> {
    fonts::install_bundled_only();
    let mut app = cell.scene.build(cell.lang, cell.theme.1);
    (cell.text.apply)(&mut app);
    check_app(cell, app, panes)
}

/// [`check_cell`] for an `App` the caller has already put in a state of its
/// own (`minimum.rs` stands five errors on one).
fn check_app(cell: &Cell, mut app: App, panes: Option<[f32; 3]>) -> Vec<Finding> {
    let size = cell.window.1;
    app.window_resized(size); // the runtime tells the app (RFC 110)
    if let Some(w) = panes {
        crate::app::panes::set_widths(&mut app.panes, size.width, w);
    }

    let mut sim = simulator(&app, size);
    let seen = probe::collect(&mut sim);
    drop(sim);

    let mut findings = probe::label_findings(&seen, size);
    findings.extend(probe::squeezed_findings(&seen, &ample_texts(cell)));

    // Assertion 2. Under a dialog the page's own scrollables are covered by
    // snora's dim, which contains the pointer: they are the page-only scene's.
    let covered: Vec<iced::Rectangle> = if matches!(
        cell.scene,
        Scene::SettingsDialog | Scene::HelpOverlay | Scene::UnsavedChangesDialog
    ) {
        let mut page = Scene::MainDashboard.build(cell.lang, cell.theme.1);
        page.window_resized(size);
        let mut sim = simulator(&page, size);
        probe::collect(&mut sim)
            .into_iter()
            .filter(|s| matches!(s.kind, probe::Kind::Scrollable { .. }))
            .map(|s| s.bounds)
            .collect()
    } else {
        Vec::new()
    };
    findings.extend(probe::scroll_findings(
        || simulator(&app, size),
        &seen,
        &covered,
    ));
    findings.sort();
    findings
}

/// The same screen in a window with room to spare, for each text's natural
/// width (`probe::squeezed_findings`).
fn ample_texts(cell: &Cell) -> Vec<probe::Seen> {
    let mut app = cell.scene.build(cell.lang, cell.theme.1);
    (cell.text.apply)(&mut app);
    let ample = Size::new(3200.0, cell.window.1.height);
    app.window_resized(ample);
    let mut sim = simulator(&app, ample);
    probe::collect(&mut sim)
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
    let mut app = cell.scene.build(cell.lang, cell.theme.1);
    app.window_resized(cell.window.1);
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

/// RFC 106 Unit A §A3 — every label fully visible and readable, and every
/// scrollable's content reachable, in every cell. **There is no list of known
/// defects** (RFC 115 §S2b emptied it): a finding is a failure.
#[test]
fn every_cell_is_clean() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    ensure_tiny_skia();
    // Measure only with the faces the harness brings, and only after proving
    // they cover every character the UI can draw (§A4).
    let fonts = fonts::bundled_fonts().unwrap_or_else(|e| panic!("{e}"));
    println!(
        "level-2 harness: measured with bundled faces only: {} ({} non-ASCII characters)",
        fonts.families.join(", "),
        fonts.characters
    );

    let started = std::time::Instant::now();
    let cells = all_cells();
    let mut found: Vec<String> = Vec::new();
    for cell in &cells {
        for f in check_cell(cell) {
            found.push(format!("{} | {} | {}", cell.id(), f.defect.name(), f.label));
        }
    }
    println!(
        "level-2 harness: {} cells in {:?}, {} findings",
        cells.len(),
        started.elapsed(),
        found.len()
    );
    rust_i18n::set_locale("en");
    assert!(
        found.is_empty(),
        "{} finding(s) in the layout matrix (`cell | defect | label`); fix the layout:\n{}",
        found.len(),
        found.join("\n")
    );
}

/// §A5 question 2 — the harness sees a label that is clipped. RFC 115 finding A
/// (the recent project's `Open` and `×` laid out with no width) was the screen
/// that proved it; with A fixed (§S2b step 3), the proof is this synthetic
/// case, and the fix is held by `every_cell_is_clean`
/// (no list) and by the next test.
#[test]
fn a_label_with_no_width_is_reported_as_collapsed() {
    use iced::{Rectangle, Size};
    let zero = probe::Seen {
        kind: Kind::Text("Open".into()),
        bounds: Rectangle::new(iced::Point::new(10.0, 10.0), Size::new(0.0, 20.0)),
        visible: None,
    };
    let found = probe::label_findings(&[zero], Size::new(800.0, 550.0));
    assert!(
        found
            .iter()
            .any(|f| f.defect == probe::Defect::Collapsed && f.label == "Open"),
        "a zero-width label must be reported; got {found:?}"
    );
}

/// RFC 115 finding A, fixed (§S2b step 3): with a long path on the recent
/// project, `Open` and `×` have width, in every language, preset and size.
#[test]
fn the_long_path_screen_keeps_the_recent_project_buttons_readable() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    ensure_tiny_skia();
    let mut problems = Vec::new();
    for cell in all_cells()
        .into_iter()
        .filter(|c| matches!(c.scene, Scene::OpeningRecentLongPath))
    {
        let want: [&str; 2] = match cell.lang {
            Lang::En => ["Open", "×"],
            Lang::Ja => ["開く", "×"],
        };
        let mut app = cell.scene.build(cell.lang, cell.theme.1);
        app.window_resized(cell.window.1);
        let mut sim = simulator(&app, cell.window.1);
        let seen = probe::collect(&mut sim);
        drop(sim);
        for label in want {
            let ok = seen.iter().any(|s| {
                matches!(&s.kind, Kind::Text(t) if t == label)
                    && s.bounds.width > 4.0
                    && s.bounds.height > 4.0
            });
            if !ok {
                problems.push(format!("{}: `{label}` has no width", cell.id()));
            }
        }
    }
    rust_i18n::set_locale("en");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// RFC 115 §S2b item F — the coach line's dismiss button keeps its label,
/// whatever the coach text's length. Independent of the matrix's findings: it
/// holds the worst case (the long Japanese sentence in the narrowest middle
/// pane, in the minimum window) and the two other cells the defect used to
/// show in.
///
/// The button's label must be on the screen with width, and must not be among
/// the findings. Its height is RFC 106 Unit B's, and is not asserted here.
#[test]
fn the_coach_dismiss_button_keeps_its_label() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    ensure_tiny_skia();
    let cells = [
        ("ja", "了解", "main-dashboard/ja/light/minimum/default"),
        ("ja", "了解", "main-dashboard/ja/light/1280x720/default"),
        ("en", "Got it", "main-dashboard/en/light/minimum/default"),
    ];
    let mut problems = Vec::new();
    for (_, label, id) in cells {
        let cell = all_cells()
            .into_iter()
            .find(|c| c.id() == id)
            .expect("the coach cell exists");
        let findings = check_cell(&cell);
        let mut app = cell.scene.build(cell.lang, cell.theme.1);
        app.window_resized(cell.window.1);
        let mut sim = simulator(&app, cell.window.1);
        let widths: Vec<f32> = probe::collect(&mut sim)
            .iter()
            .filter(|s| matches!(&s.kind, Kind::Text(t) if t == label))
            .map(|s| s.bounds.width)
            .collect();
        if widths.is_empty() || widths.iter().any(|w| *w < 1.0) {
            problems.push(format!("{id}: `{label}` has widths {widths:?}"));
        }
        if let Some(f) = findings.iter().find(|f| f.label == label) {
            problems.push(format!("{id}: `{label}` reported as {:?}", f.defect));
        }
    }
    rust_i18n::set_locale("en");
    assert!(
        problems.is_empty(),
        "the coach line's dismiss button lost its label:\n{}",
        problems.join("\n")
    );
}

/// The matrix is what RFC 106 §A3 says it is, so a refactor cannot quietly
/// shrink it: fourteen screens (§S2b step 7 added Main with the status legend open) (RFC 106 Unit C added the three that draw the inspector's other selects; RFC 115 §S2b H added the Opening screen with folders chosen; §S2b D added Main with two standing errors), two languages, four presets, two window sizes,
/// and a text-size axis that is present (with one value, until RFC 115 §S3).
#[test]
fn the_matrix_has_every_axis_and_every_screen() {
    assert_eq!(Scene::ALL.len(), 14);
    assert_eq!(Lang::ALL.len(), 2);
    assert_eq!(THEMES.len(), 4);
    assert_eq!(WINDOWS.len(), 2);
    assert_eq!(
        all_cells().len(),
        Scene::ALL.len() * WINDOWS.len() * Lang::ALL.len() * THEMES.len() * TEXT_SIZES.len()
    );
    let ids: BTreeSet<String> = all_cells().iter().map(Cell::id).collect();
    assert_eq!(ids.len(), all_cells().len(), "cell ids must be unique");
    assert!(ids.contains("main-dashboard/ja/hc-dark/minimum/default"));
}

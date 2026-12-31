//! RFC 115 §S2b step 7 — the smallest window.
//!
//! The panes' minimum widths (`app::panes`) are measured here, not guessed:
//! a pane is laid out at one width while the other two have all the room they
//! want, and every Main screen, in every language and preset, is checked. What
//! it finds can only come from the one narrow pane.

use super::scenes::{Lang, Scene, TEXT_SIZES, THEMES};
use super::*;

/// The screens that draw the three panes in every state they have.
const MAIN_SCENES: [Scene; 7] = [
    Scene::MainDashboard,
    Scene::MainLegendOpen,
    Scene::MainPendingSelected,
    Scene::MainLineMatchSelected,
    Scene::MainTemplateOpen,
    Scene::MainLineRuleEditing,
    Scene::MainRegexTarget,
];

/// Findings of every Main screen, language and preset with pane `which`
/// (0 tree, 1 middle, 2 inspector) `width` px wide and the others ample.
fn findings_at(which: usize, width: f32) -> Vec<String> {
    let ample = 1400.0;
    let mut w = [ample; 3];
    w[which] = width;
    let total = w.iter().sum::<f32>() + 2.0 * crate::app::panes::PANE_SPACING;
    let size = Size::new(total, 1400.0);
    let mut out = Vec::new();
    for scene in MAIN_SCENES {
        for lang in Lang::ALL {
            for theme in THEMES {
                let cell = Cell {
                    scene,
                    lang,
                    theme,
                    window: ("probe", size),
                    text: TEXT_SIZES[0],
                };
                for f in check_cell_with_panes(&cell, Some(w)) {
                    out.push(format!("{} {f:?}", cell.id()));
                }
            }
        }
    }
    rust_i18n::set_locale("en");
    out
}

/// The screens whose Tab stops must be whole on screen at the smallest height:
/// the Main screens, and the one with errors standing (the tightest viewport).
const WHOLE_SCENES: [Scene; 8] = [
    Scene::MainDashboard,
    Scene::MainLegendOpen,
    Scene::MainPendingSelected,
    Scene::MainLineMatchSelected,
    Scene::MainTemplateOpen,
    Scene::MainLineRuleEditing,
    Scene::MainRegexTarget,
    Scene::MainTwoErrors,
];

/// **Focus on a row that is not whole on screen**, as a finding (review 112,
/// RFC 115 §S2b step 6d). Pane `which` is `width` px wide, the others ample, in
/// a window of the smallest *height*; Tab visits every stop and each must be
/// whole inside its scrollable's viewport. A tree row for a long file name
/// grows as the tree narrows, and past the viewport's height no scroll can
/// make it whole: a minimum that shows every label is not yet a minimum that
/// lets a reader see where focus is.
fn whole_findings_at(which: usize, width: f32) -> Vec<String> {
    use super::session::Session;
    let ample = 1400.0;
    let mut w = [ample; 3];
    w[which] = width;
    let total = w.iter().sum::<f32>() + 2.0 * crate::app::panes::PANE_SPACING;
    let size = Size::new(total, crate::app::panes::MIN_WINDOW_H);
    let mut out = Vec::new();
    for scene in WHOLE_SCENES {
        for lang in Lang::ALL {
            for (tn, theme) in THEMES {
                let mut s = Session::new(scene.build(lang, theme), size);
                // After the session is built: building it fits the panes to
                // their minimums, and a pane *below* its minimum is what is
                // being measured here.
                crate::app::panes::set_widths(&mut s.app.panes, total, w);
                s.settle();
                for _ in 0..s.controls().len() {
                    s.press_tab(false);
                    let Some(c) = s.focused() else { break };
                    let seen = c.visible.map_or(0.0, |v| v.height);
                    if (seen - c.bounds.height).abs() > 0.5 {
                        out.push(format!(
                            "{}/{}/{tn}: focus on {:?}, {:.0} px tall, {:.0} px on screen",
                            scene.name(),
                            lang.code(),
                            c.label,
                            c.bounds.height,
                            seen
                        ));
                    }
                }
            }
        }
    }
    rust_i18n::set_locale("en");
    out
}

/// What the minimum test counts: the layout's findings, and focus on a stop
/// that is not whole.
fn pane_findings_at(which: usize, width: f32) -> Vec<String> {
    let mut out = findings_at(which, width);
    out.extend(whole_findings_at(which, width));
    out
}

/// The distinct labels with a finding, over every Main screen, language and
/// preset, in a window of `size` (the app fits the panes itself).
fn labels_in_window(size: Size) -> std::collections::BTreeSet<String> {
    let mut seen = std::collections::BTreeSet::new();
    for scene in MAIN_SCENES {
        for lang in Lang::ALL {
            for theme in THEMES {
                let cell = Cell {
                    scene,
                    lang,
                    theme,
                    window: ("probe", size),
                    text: TEXT_SIZES[0],
                };
                for f in check_cell(&cell) {
                    seen.insert(format!("{}:{}", f.defect.name(), f.label));
                }
            }
        }
    }
    rust_i18n::set_locale("en");
    seen
}

fn ranges(ws: &[f32]) -> String {
    let mut out = Vec::new();
    let mut i = 0;
    while i < ws.len() {
        let mut j = i;
        while j + 1 < ws.len() && ws[j + 1] == ws[j] + 4.0 {
            j += 1;
        }
        out.push(format!("{}..{}", ws[i], ws[j]));
        i = j + 1;
    }
    out.join(", ")
}

#[test]
#[ignore = "a developer's measurement, not a check"]
fn dump_pane_minimums() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    ensure_tiny_skia();
    for (which, name) in ["tree", "middle", "inspector"].into_iter().enumerate() {
        let mut failing = Vec::new();
        let mut last = std::collections::BTreeSet::new();
        let mut width = 96.0f32;
        while width <= 640.0 {
            let mut seen = std::collections::BTreeSet::new();
            for f in findings_at(which, width) {
                let (_, rest) = f.split_once(' ').unwrap();
                seen.insert(rest.to_string());
            }
            if !seen.is_empty() {
                failing.push(width);
                last = seen;
            }
            width += 4.0;
        }
        println!("{name}: failing {}", ranges(&failing));
        println!("{name}: at the last failing width: {:?}", last);
    }
}

/// `W` and `H` ranges are `from..to` (step 4); the other is held at `ample`.
/// What opening in the shares gives each pane, against the
/// 50 / 25 / 25 the grid opened at. Run with `--ignored --nocapture`.
#[test]
#[ignore = "a developer's measurement, not a check"]
fn dump_opening_widths() {
    use crate::app::panes::opening_widths;
    for total in [MIN_WINDOW_W, 1280.0, 1440.0, 1920.0] {
        let available = total - 2.0 * PANE_SPACING;
        let tree = (total * 0.5 - PANE_SPACING / 2.0).round();
        let rest = total - tree - PANE_SPACING;
        let diff = (rest * 0.5 - PANE_SPACING / 2.0).round();
        let old = [tree, diff, rest - diff - PANE_SPACING];
        let new = opening_widths(total);
        eprintln!(
            "{total:>6} px (room {available}): was {old:?}, now {new:?}, change {:?}",
            [new[0] - old[0], new[1] - old[1], new[2] - old[2]]
        );
    }
}

#[test]
#[ignore = "a developer's measurement, not a check"]
fn dump_window_sweep() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    ensure_tiny_skia();
    let axis = std::env::var("AXIS").expect("AXIS=w|h");
    let from: f32 = std::env::var("FROM").unwrap().parse().unwrap();
    let to: f32 = std::env::var("TO").unwrap().parse().unwrap();
    let ample: f32 = std::env::var("AMPLE").unwrap().parse().unwrap();
    let mut failing = Vec::new();
    let mut last = std::collections::BTreeSet::new();
    let mut v = from;
    while v <= to {
        let size = if axis == "w" {
            Size::new(v, ample)
        } else {
            Size::new(ample, v)
        };
        let seen = labels_in_window(size);
        if !seen.is_empty() {
            failing.push(v);
            last = seen;
        }
        v += 4.0;
    }
    println!("{axis}: failing {}", ranges(&failing));
    println!("{axis}: at the last failing size: {:?}", last);
}

#[test]
#[ignore = "a developer's measurement, not a check"]
fn dump_pane_findings_at() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    ensure_tiny_skia();
    let which: usize = std::env::var("PANE").unwrap().parse().unwrap();
    let width: f32 = std::env::var("W").unwrap().parse().unwrap();
    let mut seen = std::collections::BTreeSet::new();
    for f in pane_findings_at(which, width) {
        seen.insert(f);
    }
    for f in seen {
        println!("{f}");
    }
}

/// The height of the error region with `n` errors standing, in each language,
/// in a window `w` wide.
#[test]
#[ignore = "a developer's measurement, not a check"]
fn dump_region_height() {
    use super::session::Session;
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    ensure_tiny_skia();
    fonts::install_bundled_only();
    let w: f32 = std::env::var("W").unwrap().parse().unwrap();
    for lang in Lang::ALL {
        for n in [1usize, 2] {
            let mut app = Scene::MainDashboard.build(lang, THEMES[0].1);
            super::toast::stand_two_errors(&mut app);
            app.errors.truncate(n);
            let size = Size::new(w, 1400.0);
            app.window_resized(size);
            let mut s = Session::new(app, size);
            for (name, r) in s.named() {
                if name.contains(crate::app::view::ERROR_REGION_ID) {
                    println!(
                        "REGION {} errors={n}: {}x{}",
                        lang.code(),
                        r.width,
                        r.height
                    );
                }
            }
        }
    }
    rust_i18n::set_locale("en");
}

// ── The checks ───────────────────────────────────────────────────────────

use crate::app::panes::{
    self, DIFF_MIN_W, INSPECTOR_MIN_W, MAIN_MIN_H, MIN_WINDOW, MIN_WINDOW_H, MIN_WINDOW_W,
    PANE_SPACING, TOOLBAR_MIN_W, TREE_MIN_W,
};

/// One constant: the window's minimum is what `main.rs` hands to the window
/// system, what the matrix's smallest cell is, and what the panes' minimums
/// and the toolbar add up to.
#[test]
fn the_minimum_window_is_one_derived_constant() {
    assert_eq!(WINDOWS[0].1, MIN_WINDOW, "the matrix's smallest cell");
    assert_eq!(MIN_WINDOW, Size::new(MIN_WINDOW_W, MIN_WINDOW_H));
    let panes_need = TREE_MIN_W + DIFF_MIN_W + INSPECTOR_MIN_W + 2.0 * PANE_SPACING;
    assert!(
        MIN_WINDOW_W >= panes_need && MIN_WINDOW_W >= TOOLBAR_MIN_W,
        "the window's width covers both the panes ({panes_need}) and the toolbar ({TOOLBAR_MIN_W})"
    );
    assert!(
        MIN_WINDOW_W == panes_need || MIN_WINDOW_W == TOOLBAR_MIN_W,
        "and is exactly the larger of them"
    );
    assert_eq!(MIN_WINDOW_H, MAIN_MIN_H + panes::ERROR_FLOOR_H);
    assert_eq!(
        PANE_SPACING,
        snora::design::Tokens::light().spacing.xs,
        "the grid's gap is the design's `xs`"
    );
}

/// The measured minimums are the smallest: a pane is clean at its minimum and
/// is not clean four pixels below it (a minimum that has gone slack no longer
/// says what the layout needs, and the window is bigger than it has to be).
#[test]
fn each_pane_is_clean_at_its_minimum_and_not_four_pixels_below() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    ensure_tiny_skia();
    let mut problems = Vec::new();
    for (which, name, min) in [
        (0, "tree", TREE_MIN_W),
        (1, "middle", DIFF_MIN_W),
        (2, "inspector", INSPECTOR_MIN_W),
    ] {
        let at = pane_findings_at(which, min);
        if !at.is_empty() {
            problems.push(format!(
                "the {name} pane is not clean at its minimum of {min}: {:?}",
                &at[..at.len().min(3)]
            ));
        }
        if pane_findings_at(which, min - 4.0).is_empty() {
            problems.push(format!(
                "the {name} pane is still clean at {} px: its minimum {min} is slack",
                min - 4.0
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The same for the window: the toolbar's width, and the Main screen's height
/// with the legend open and an entry selected.
#[test]
fn the_window_is_clean_at_its_minimum_and_not_four_pixels_below() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    ensure_tiny_skia();
    let tall = Size::new(MIN_WINDOW_W, MAIN_MIN_H);
    let mut problems = Vec::new();
    let at = labels_in_window(tall);
    if !at.is_empty() {
        problems.push(format!("not clean at {tall:?}: {at:?}"));
    }
    if labels_in_window(Size::new(MIN_WINDOW_W - 4.0, MAIN_MIN_H)).is_empty() {
        problems.push(format!("still clean {} px narrower", 4));
    }
    if labels_in_window(Size::new(MIN_WINDOW_W, MAIN_MIN_H - 4.0)).is_empty() {
        problems.push(format!("still clean {} px shorter", 4));
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

fn app_with_panes(total: f32) -> crate::app::App {
    let mut app = Scene::MainDashboard.build(Lang::En, THEMES[0].1);
    app.window_resized(Size::new(total, 800.0));
    app
}

/// Level 1: a divider dragged past a pane's minimum is held at it, whichever
/// divider, whichever way; the three widths always add up to the grid.
#[test]
fn a_divider_cannot_squeeze_a_pane_below_its_minimum() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    for total in [MIN_WINDOW_W, 1280.0, 1920.0] {
        for ratio in [0.0f32, 0.02, 0.2, 0.5, 0.8, 0.98, 1.0] {
            for pick_outer in [true, false] {
                let mut app = app_with_panes(total);
                let (outer, inner) = panes::dividers(&app.panes).expect("three panes");
                let split = if pick_outer { outer } else { inner };
                let _ = app.update(crate::app::Message::PaneResized(
                    iced::widget::pane_grid::ResizeEvent { split, ratio },
                ));
                let w = panes::widths(&app.panes, total).unwrap();
                for (got, min) in w.iter().zip(panes::MIN_WIDTHS) {
                    assert!(
                        *got + 0.5 >= min,
                        "{total} px, divider {pick_outer} dragged to {ratio}: widths {w:?} are \\
                         under the minimums {:?}",
                        panes::MIN_WIDTHS
                    );
                }
                let sum: f32 = w.iter().sum::<f32>() + 2.0 * PANE_SPACING;
                assert!(
                    (sum - total).abs() <= 1.0,
                    "{total} px, dragged to {ratio}: widths {w:?} add up to {sum}"
                );
            }
        }
    }
    rust_i18n::set_locale("en");
}

/// Level 1 (RFC 115 §S2b step 4, review 111): the Main screen **opens** in the
/// shares `OPENING_SHARES` names, never under a pane's minimum, with the tree
/// (which needs least) no longer the widest. The shares are held to the minimums
/// at the smallest window, where they are tightest.
#[test]
fn the_panes_open_in_the_shares_and_never_under_a_minimum() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let share: f32 = panes::OPENING_SHARES.iter().sum();
    for total in [MIN_WINDOW_W, 1000.0, 1280.0, 1920.0, 2560.0] {
        let w = panes::opening_widths(total);
        let available = total - 2.0 * PANE_SPACING;
        assert_eq!(w.iter().sum::<f32>(), available, "{total} px: {w:?}");
        for ((got, min), s) in w.iter().zip(panes::MIN_WIDTHS).zip(panes::OPENING_SHARES) {
            assert!(
                *got >= min,
                "{total} px: opens at {w:?}, under the minimums {:?}: the shares are too thin \
                 for this window",
                panes::MIN_WIDTHS
            );
            assert!(
                (*got - available * s / share).abs() <= 1.5,
                "{total} px: {got} is not {s}/{share} of {available}"
            );
        }
        assert!(
            w[0] < w[1],
            "{total} px: the tree must not open wider than the middle pane: {w:?}"
        );
    }
    // A grid with no room beyond the minimums gets the minimums.
    assert_eq!(
        panes::opening_widths(panes::MIN_WIDTHS.iter().sum::<f32>() + 2.0 * PANE_SPACING),
        panes::MIN_WIDTHS
    );
    assert_eq!(panes::opening_widths(300.0), panes::MIN_WIDTHS);

    // And a Main screen, freshly loaded, is laid out that way.
    let app = Scene::MainDashboard.build(Lang::En, THEMES[0].1);
    let got = panes::widths(&app.panes, app.window_size.width).unwrap();
    let want = panes::opening_widths(app.window_size.width);
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() <= 1.0, "opened at {got:?}, want {want:?}");
    }
    rust_i18n::set_locale("en");
}

/// Level 1: shrinking the window takes the panes down with it and never past
/// their minimums, from a layout the reader had widened on one side.
#[test]
fn shrinking_the_window_keeps_every_pane_at_its_minimum() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut app = app_with_panes(1920.0);
    let (outer, _) = panes::dividers(&app.panes).unwrap();
    let _ = app.update(crate::app::Message::PaneResized(
        iced::widget::pane_grid::ResizeEvent {
            split: outer,
            ratio: 0.7,
        },
    ));
    for total in [1600.0, 1280.0, 1000.0, MIN_WINDOW_W] {
        app.window_resized(Size::new(total, 800.0));
        let w = panes::widths(&app.panes, total).unwrap();
        for (got, min) in w.iter().zip(panes::MIN_WIDTHS) {
            assert!(
                *got + 0.5 >= min,
                "{total} px: widths {w:?} under {:?}",
                panes::MIN_WIDTHS
            );
        }
    }
    rust_i18n::set_locale("en");
}

/// Five errors at the minimum window: the region stops at its bound, so the
/// panes keep their minimum height, and the matrix is clean.
#[test]
fn five_errors_at_the_minimum_window_leave_the_panes_their_height() {
    use super::session::Session;
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    ensure_tiny_skia();
    let mut problems = Vec::new();
    for lang in Lang::ALL {
        for theme in THEMES {
            let cell = Cell {
                scene: Scene::MainTwoErrors,
                lang,
                theme,
                window: ("minimum", MIN_WINDOW),
                text: TEXT_SIZES[0],
            };
            let mut app = cell.scene.build(lang, theme.1);
            for n in 0..3 {
                let _ = app.update(crate::app::Message::RerunDiffReady(Err(format!(
                    "[AAAI-ROOT-UNAVAILABLE] Select a physical directory ({n})"
                ))));
            }
            assert_eq!(app.errors.len(), 5);
            app.window_resized(MIN_WINDOW);
            let mut s = Session::new(app, MIN_WINDOW);
            let region = s
                .named()
                .into_iter()
                .find(|(n, _)| n.contains(crate::app::view::ERROR_REGION_ID))
                .map(|(_, r)| r)
                .expect("the region");
            let bound = panes::error_region_max_h(MIN_WINDOW.height);
            if region.height > bound + probe::TOL {
                problems.push(format!(
                    "{}/{}: the region is {} px, over its bound {bound}",
                    lang.code(),
                    theme.0,
                    region.height
                ));
            }
            assert_eq!(bound, MIN_WINDOW_H - MAIN_MIN_H);
            let app = s.app;
            for f in check_app(&cell, app, None) {
                problems.push(format!("{}/{}: {f:?}", lang.code(), theme.0));
            }
        }
    }
    rust_i18n::set_locale("en");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

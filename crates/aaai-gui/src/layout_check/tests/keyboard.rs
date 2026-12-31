//! RFC 106 Unit B, B5 — what the keyboard can do, checked on the real widget
//! tree through [`super::session::Session`].
//!
//! Four checks, each over the cells the layout matrix uses (scene × language ×
//! preset × window), except where a check says why it uses fewer:
//!
//! 1. `every_tab_stop_is_big_enough` — B5.1, the measured hit area.
//! 2. `tab_visits_every_control_once_in_reading_order` — B5.2, and that no
//!    Tab stop is left out of sight (no exceptions, RFC 115 §S2b); `tab_onto_a_file_tree_row_below_the_fold_scrolls_it_into_view` — Unit C, C3.
//! 3. `the_unsaved_changes_dialog_opens_on_stay_here` — B5.3 (and B4).
//! 4. `pressing_a_control_keeps_focus_on_it` — B5.4.
//!
//! **What the Tab checks cannot see.** Tab is a key press into the interface
//! (`Session::press_tab`): since snora 0.77 `render` answers it itself and the
//! application wires nothing. The subscription's own key table is not run
//! (`modal.rs` runs it, and asserts it answers no Tab). A control
//! *beneath* a dialog used to be a Tab stop (B6); since RFC 110 snora's dialog
//! layer takes the page out of the focus order, and
//! `tab_visits_every_control_once_in_reading_order` asserts there are none.

use super::scenes::{Lang, Scene, THEMES, WINDOWS};
use super::session::{Control, Session};
use crate::app::Message;
use crate::i18n::LOCALE_OWNER;
use aaai::profile::prefs::Theme;
use iced::Size;
use iced::keyboard::{Key, key::Named};

const WINDOW: Size = Size::new(1280.0, 720.0);
const MIN: f32 = 44.0;
const TOL: f32 = 0.5;

fn enter() -> Key {
    Key::Named(Named::Enter)
}

/// A control named by the application (`keeps_focus`, `.id`) has an id that
/// survives a rebuild; an unnamed one gets a fresh unique id on every build.
fn is_named(id: &iced::widget::Id) -> bool {
    format!("{id:?}").contains("Custom")
}

fn named_like(c: &Control, prefix: &str) -> bool {
    c.id.as_ref()
        .is_some_and(|id| is_named(id) && format!("{id:?}").contains(&format!("\"{prefix}")))
}

/// The page's own Tab stops, beneath a dialog: the stops of the same cell
/// without the dialog. Under a dialog none of them may be a stop (RFC 110).
fn page_controls(lang: Lang, theme: Theme, window: Size) -> Vec<Control> {
    Session::new(Scene::MainDashboard.build(lang, theme), window).controls()
}

/// The same stop: same label, same place.
fn same_stop(a: &Control, b: &Control) -> bool {
    a.label == b.label
        && (a.bounds.x - b.bounds.x).abs() < TOL
        && (a.bounds.y - b.bounds.y).abs() < TOL
        && (a.bounds.width - b.bounds.width).abs() < TOL
}

fn is_dialog(scene: Scene) -> bool {
    matches!(
        scene,
        Scene::SettingsDialog | Scene::HelpOverlay | Scene::UnsavedChangesDialog
    )
}

fn each_cell(mut f: impl FnMut(Scene, Lang, (&'static str, Theme), (&'static str, Size))) {
    for scene in Scene::ALL {
        for lang in Lang::ALL {
            for theme in THEMES {
                for window in WINDOWS {
                    f(scene, lang, theme, window);
                }
            }
        }
    }
}

// ── B5.1 — the hit area, measured ─────────────────────────────────────────

/// **The plain rule, with no exception** (RFC 115 §S2b step 4): every Tab stop
/// is at least 44 × 44 in every cell. A text field is a Tab stop, so it is held
/// to the same size as a button.
#[test]
fn every_tab_stop_is_big_enough() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut stops = 0usize;
    let mut failures = Vec::new();
    each_cell(|scene, lang, (tn, theme), (wn, window)| {
        let mut s = Session::new(scene.build(lang, theme), window);
        for c in s.controls() {
            stops += 1;
            if c.bounds.width >= MIN - TOL && c.bounds.height >= MIN - TOL {
                continue;
            }
            failures.push(format!(
                "{}/{}/{tn}/{wn}: {:?} is {:.1} x {:.1}{}",
                scene.name(),
                lang.code(),
                c.label,
                c.bounds.width,
                c.bounds.height,
                if c.text_field { " (a text field)" } else { "" }
            ));
        }
    });
    rust_i18n::set_locale("en");
    eprintln!("{stops} Tab stops measured");
    assert!(
        failures.is_empty(),
        "{} Tab stop(s) are below 44 x 44:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

// ── B5.2 — Tab, once each, in reading order ───────────────────────────────

/// Two controls are in the same column when their horizontal extents overlap
/// by at least half of the narrower one.
fn same_column(a: iced::Rectangle, b: iced::Rectangle) -> bool {
    let overlap = (a.x + a.width).min(b.x + b.width) - a.x.max(b.x);
    overlap >= 0.5 * a.width.min(b.width).max(1.0)
}

/// Tab over `n` stops from a fresh session; the focused control after each.
fn tab_through(s: &mut Session, n: usize) -> Vec<Control> {
    (0..n)
        .map(|_| {
            s.press_tab(false);
            s.focused().expect("Tab left nothing focused mid-cycle")
        })
        .collect()
}

/// A stop that cannot be seen: none of it is inside any enclosing viewport.
fn fully_visible(c: &Control) -> bool {
    c.visible.is_some_and(|v| {
        (v.width - c.bounds.width).abs() < TOL && (v.height - c.bounds.height).abs() < TOL
    })
}

#[test]
fn tab_visits_every_control_once_in_reading_order() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    let mut off_screen = std::collections::BTreeMap::<&'static str, usize>::new();
    let mut examples = Vec::new();
    each_cell(|scene, lang, (tn, theme), (wn, window)| {
        let cell = format!("{}/{}/{tn}/{wn}", scene.name(), lang.code());
        let mut s = Session::new(scene.build(lang, theme), window);
        let order = s.controls();
        let n = order.len();
        let visited = tab_through(&mut s, n);

        // Once each: the n-th Tab visits the n-th control in tree order. A
        // control skipped, or visited twice, shifts every later pair.
        for (i, (want, got)) in order.iter().zip(&visited).enumerate() {
            let same = (want.bounds.x - got.bounds.x).abs() < TOL
                && (want.bounds.y - got.bounds.y).abs() < TOL
                && (want.bounds.width - got.bounds.width).abs() < TOL;
            if !same {
                failures.push(format!(
                    "{cell}: Tab #{i} reached {:?} at {:?}, tree order has {:?} at {:?}",
                    got.label, got.bounds, want.label, want.bounds
                ));
            }
        }
        // After the last, Tab goes round to the first, and Shift+Tab from the
        // first goes back to the last (snora 0.78, RFC-163: a press never
        // leaves the window with nothing focused). Before 0.78 focus left.
        if let (Some(first), Some(last)) = (order.first(), order.last()) {
            s.press_tab(false);
            if !s.focused().is_some_and(|c| same_stop(&c, first)) {
                failures.push(format!(
                    "{cell}: Tab after the last stop did not go round to {:?}, focus is on {:?}",
                    first.label,
                    s.focused().map(|c| c.label)
                ));
            }
            s.press_tab(true);
            if !s.focused().is_some_and(|c| same_stop(&c, last)) {
                failures.push(format!(
                    "{cell}: Shift+Tab on the first stop did not go round to {:?}, focus is on {:?}",
                    last.label,
                    s.focused().map(|c| c.label)
                ));
            }
        }

        // RFC 110 — under a dialog the page is out of the Tab order: no stop
        // of the page behind it is among the dialog's (it used to be 240 of
        // them across the matrix, B6).
        if is_dialog(scene) {
            let page = page_controls(lang, theme, window);
            let behind = order
                .iter()
                .filter(|c| page.iter().any(|p| same_stop(c, p)))
                .count();
            if behind > 0 {
                failures.push(format!(
                    "{cell}: {behind} Tab stop(s) of the page behind the dialog"
                ));
            }
        }
        // Geometry is compared only for controls that were on screen **before
        // any Tab**: `bounds` are laid out in the scrollable's own, unscrolled
        // space, which is the screen's only where nothing has scrolled. A
        // control that Tab scrolls into view (snora 0.69) is ordered by the
        // tree, which the loop above has already checked.
        let on_screen_at_rest: Vec<bool> = order.iter().map(fully_visible).collect();
        {
            let seen: Vec<&Control> = (0..n)
                .filter(|&i| on_screen_at_rest[i])
                .map(|i| &visited[i])
                .collect();
            for (i, a) in seen.iter().enumerate() {
                for b in &seen[i + 1..] {
                    if same_column(a.bounds, b.bounds) && b.bounds.y + TOL < a.bounds.y {
                        failures.push(format!(
                            "{cell}: {:?} is visited before {:?}, which is above it in the same column",
                            a.label, b.label
                        ));
                    }
                }
            }
        }

        // Focus on a control the reader cannot see: counted per cell, below.
        let hidden: Vec<&Control> = visited.iter().filter(|c| !fully_visible(c)).collect();
        for c in &hidden {
            examples.push(format!(
                "{cell}: {:?} at {:?}, visible {:?}",
                c.label, c.bounds, c.visible
            ));
        }
        let worst = off_screen.entry(scene.name()).or_default();
        *worst = (*worst).max(hidden.len());
    });
    rust_i18n::set_locale("en");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    eprintln!("Tab stops not fully on screen, worst cell per scene: {off_screen:?}");
    let got: Vec<(&str, usize)> = off_screen.into_iter().filter(|(_, n)| *n > 0).collect();
    assert!(
        got.is_empty(),
        "Tab stops sit outside their scrollable's viewport, worst cell per scene: {got:?}. \
         A control the reader cannot see must not hold focus; there is no list of exceptions:\n  {}",
        examples.join("\n  ")
    );
}

/// RFC 115 §S2b step 6c: **one press moves focus one stop.** snora 0.77's
/// `render` answers Tab, and so did we until that step; had both stayed, the
/// first press would land on the second stop. Checked on a page and on a dialog
/// (the two places the application used to wire the key), forward and back.
#[test]
fn one_tab_press_moves_focus_exactly_one_stop() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let index = |s: &mut Session| s.controls().iter().position(|c| c.focused);
    let mut failures = Vec::new();
    for scene in [
        Scene::MainDashboard,
        Scene::MainPendingSelected,
        Scene::SettingsDialog,
    ] {
        let mut s = Session::new(scene.build(Lang::En, THEMES[0].1), WINDOW);
        let cell = scene.name();
        let stops = s.controls().len();
        if stops < 4 {
            failures.push(format!("{cell}: only {stops} stops, too few to tell"));
            continue;
        }
        // Forward: the k-th press stands on the k-th stop (index k - 1).
        for k in 0..4 {
            s.press_tab(false);
            let got = index(&mut s);
            if got != Some(k) {
                failures.push(format!(
                    "{cell}: Tab press #{} stands on stop {got:?}, want {k}",
                    k + 1
                ));
            }
        }
        // Back: Shift+Tab from stop 3 goes to stop 2, then 1.
        for k in [2, 1] {
            s.press_tab(true);
            let got = index(&mut s);
            if got != Some(k) {
                failures.push(format!(
                    "{cell}: Shift+Tab stands on stop {got:?}, want {k}"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// RFC 106 Unit C, C3 (it was Unit B's "recorded, not fixed"): Tab onto a file
/// -tree row below the fold scrolls the row into view. Before snora 0.69 it
/// left the focus on a row nobody could see. The test is not vacuous: it
/// first checks that rows *are* below the fold before any Tab.
#[test]
fn tab_onto_a_file_tree_row_below_the_fold_scrolls_it_into_view() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new(
        Scene::MainPendingSelected.build(Lang::En, Theme::Light),
        crate::app::panes::MIN_WINDOW,
    );
    let at_rest = s.controls();
    let below_the_fold: Vec<usize> = at_rest
        .iter()
        .enumerate()
        .filter(|(_, c)| !fully_visible(c) && (named_like(c, "entry:") || named_like(c, "node:")))
        .map(|(i, _)| i)
        .collect();
    assert!(
        !below_the_fold.is_empty(),
        "no tree row is below the fold in the minimum window: the scene no longer proves anything"
    );
    let visited = tab_through(&mut s, at_rest.len());
    rust_i18n::set_locale("en");
    for i in below_the_fold {
        assert!(
            fully_visible(&visited[i]),
            "Tab #{i} focused {:?}, which is still outside the tree's viewport",
            visited[i].label
        );
    }
}

// ── B5.3 — the dialog opens on its safe choice (B4) ───────────────────────

#[test]
fn the_unsaved_changes_dialog_opens_on_stay_here() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    for lang in Lang::ALL {
        let mut app = Scene::MainDashboard.build(lang, Theme::Light);
        app.dirty = true;
        let mut s = Session::new(app, WINDOW);
        assert!(
            s.focused().is_none(),
            "nothing should be focused before the dialog opens"
        );
        s.run_known_task(Message::BackToOpening);
        assert!(
            s.app.nav_guard_open,
            "{}: the dialog did not open",
            lang.code()
        );
        let f = s
            .focused()
            .unwrap_or_else(|| panic!("{}: the dialog opened with nothing focused", lang.code()));
        assert!(
            named_like(&f, crate::views::nav_guard::KEEP_REVIEWING_ID),
            "{}: focus is on {:?}, not on Stay here",
            lang.code(),
            f.label
        );
        // …and it is the safe one: pressing Enter keeps the user here.
        let msgs = s.tap(enter());
        assert!(
            matches!(msgs.as_slice(), [Message::NavGuardCancel]),
            "{}: Enter on the dialog's first focus did {msgs:?}",
            lang.code()
        );
    }
    rust_i18n::set_locale("en");
}

// ── B5.4 — pressing a control does not lose focus ─────────────────────────

/// Why pressing a control may end with it no longer focused. Keyed by the
/// message the press publishes; **each reason is the whole justification**, and
/// "it currently loses focus" is not one.
fn focus_may_move(message: &str) -> Option<&'static str> {
    let name = message.split(['(', ' ', '{']).next().unwrap_or(message);
    Some(match name {
        // Navigates: the screen it was on is gone.
        "BackToOpening" => "leaves the Main screen for Opening",
        "LoadProfile" => "leaves Opening for Main",
        // Opens or closes a dialog; where focus goes is B4's, on purpose.
        "OpenSettings" => "opens the Settings dialog",
        "ToggleHelp" => "opens or closes the help overlay",
        "CloseHelp" | "CloseSettings" | "SaveSettings" => "closes the dialog it is in",
        "NavGuardCancel" | "NavGuardDiscardAndLeave" | "NavGuardSaveAndLeave" => {
            "closes the dialog it is in"
        }
        // Removes itself.
        "DismissCoach" => "removes itself",
        "DeleteProfile" => "removes its own row",
        "SettingsIgnoreDirRemove" | "RemoveLineRule" => "removes its own row",
        // Replaced by what it opens, in place.
        "EditRule" => "the rule's row is replaced by its editor",
        // The list takes the page's place until it closes; see
        // `closing_a_select_gives_focus_back_to_its_trigger`.
        "SelectOpenChanged" => "opens its list over the page",
        // Moves on by design: it is "Save and continue".
        "ApproveAndSave" => "selects the next entry, so its own row is gone",
        _ => return None,
    })
}

/// Did focus stay on `before`? A named control is found again by its id; an
/// unnamed one has a fresh id on every build, so it is found by its text.
fn still_focused(before: &Control, after: Option<&Control>) -> bool {
    let Some(after) = after else { return false };
    match (&before.id, &after.id) {
        (Some(b), Some(a)) if is_named(b) => b == a,
        _ => after.label == before.label,
    }
}

#[test]
fn pressing_a_control_keeps_focus_on_it() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    let mut moved = std::collections::BTreeMap::<&'static str, usize>::new();
    let mut pressed = 0usize;
    for scene in Scene::ALL {
        for lang in Lang::ALL {
            for (wn, window) in WINDOWS {
                let theme = Theme::Light;
                let n = Session::new(scene.build(lang, theme), window)
                    .controls()
                    .len();
                for i in 0..n {
                    let mut s = Session::new(scene.build(lang, theme), window);
                    for _ in 0..=i {
                        s.press_tab(false);
                    }
                    let Some(before) = s.focused() else {
                        failures.push(format!("{}: Tab #{i} focused nothing", scene.name()));
                        continue;
                    };
                    let msgs = s.tap(enter());
                    let names: Vec<String> = msgs.iter().map(|m| format!("{m:?}")).collect();
                    s.deliver(msgs);
                    pressed += 1;
                    if still_focused(&before, s.focused().as_ref()) {
                        continue;
                    }
                    match names.iter().find_map(|m| focus_may_move(m)) {
                        // RFC 115 §S2b 6b, snora 0.75: a control that becomes
                        // disabled lets go of focus, to nothing. *Approve and
                        // save* is the one control whose own press can disable
                        // it (the next entry has no reason yet), so focus may
                        // move off it, but **never to nothing**. The other
                        // reasons below close, open or remove, and where focus
                        // goes then is RFC 110 B4's and snora's removal rule.
                        Some(reason)
                            if reason.starts_with("selects the next entry")
                                && s.focused().is_none() =>
                        {
                            failures.push(format!(
                                "{}/{}/{wn}: Enter on {:?} ({names:?}) left focus on nothing",
                                scene.name(),
                                lang.code(),
                                before.label,
                            ))
                        }
                        Some(reason) => *moved.entry(reason).or_default() += 1,
                        None => failures.push(format!(
                            "{}/{}/{wn}: Enter on {:?} ({names:?}) left focus on {:?}",
                            scene.name(),
                            lang.code(),
                            before.label,
                            s.focused().map(|c| c.label)
                        )),
                    }
                }
            }
        }
    }
    rust_i18n::set_locale("en");
    eprintln!("{pressed} presses; focus legitimately moved: {moved:?}");
    assert!(
        failures.is_empty(),
        "{} control(s) lost focus when pressed, and are not a named exception:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
}

/// RFC 106 Unit C, C4: an open select's list takes the page's place (while it
/// is open the page's controls are not reachable, only the list's), so Enter on
/// the trigger leaves "no focused control" until it closes. That is the reason
/// `SelectOpenChanged` is in `focus_may_move`; this test is the other half of
/// it: closing gives focus back to the same trigger.
#[test]
fn closing_a_select_gives_focus_back_to_its_trigger() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    for window in [crate::app::panes::MIN_WINDOW, Size::new(1280.0, 720.0)] {
        let mut s = Session::new(
            Scene::MainPendingSelected.build(Lang::En, Theme::Light),
            window,
        );
        let n = s.controls().len();
        let mut found = false;
        for i in 0..n {
            let mut s = Session::new(
                Scene::MainPendingSelected.build(Lang::En, Theme::Light),
                window,
            );
            for _ in 0..=i {
                s.press_tab(false);
            }
            let Some(before) = s.focused() else { continue };
            if !before.label.contains('▾') {
                continue;
            }
            found = true;
            let msgs = s.tap(enter());
            assert!(
                msgs.iter()
                    .any(|m| matches!(m, Message::SelectOpenChanged(_, true))),
                "Enter on {:?} did not open its list: {msgs:?}",
                before.label
            );
            s.deliver(msgs);
            let id = s.app.open_select.expect("Enter opened a select");
            s.deliver(vec![Message::SelectOpenChanged(id, false)]);
            let after = s.focused();
            assert!(
                after.as_ref().is_some_and(|a| a.label == before.label),
                "after closing, focus is on {:?}, not on {:?}",
                after.map(|c| c.label),
                before.label
            );
        }
        drop(s);
        assert!(
            found,
            "no select trigger is a Tab stop at {window:?}: the test proves nothing"
        );
    }
    rust_i18n::set_locale("en");
}

/// RFC 115 §S2b step 6d (snora 0.78): **a select closes on a click outside it
/// and on Escape.** snora publishes the click as the layout's `on_close_menus`
/// message (we set one: `Message::CloseMenus`) and Escape as
/// `on_open_change(false)`; the application only has to act on both. Before
/// this step `CloseMenus` did nothing, and a click beside an open list left it
/// open. Opened by the keyboard, as a reader does, on a page and in a dialog.
#[test]
fn a_click_outside_an_open_select_closes_it_and_so_does_escape() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut proved = 0;
    for (scene, window) in [
        (Scene::MainPendingSelected, WINDOW),
        (Scene::SettingsDialog, WINDOW),
    ] {
        let open_one = |s: &mut Session| -> bool {
            let n = s.controls().len();
            for _ in 0..n {
                s.press_tab(false);
                let Some(c) = s.focused() else { return false };
                if c.label.contains('▾') {
                    let msgs = s.tap(enter());
                    s.deliver(msgs);
                    return s.app.open_select.is_some();
                }
            }
            false
        };
        // A click outside: the page's far corner, which is no control.
        let mut s = Session::new(scene.build(Lang::En, Theme::Light), window);
        assert!(
            open_one(&mut s),
            "{}: no select could be opened",
            scene.name()
        );
        let msgs = s.click_at(iced::Point::new(window.width - 3.0, window.height - 3.0));
        assert!(
            !msgs.is_empty(),
            "{}: a click outside an open select published nothing",
            scene.name()
        );
        s.deliver(msgs);
        assert_eq!(
            s.app.open_select,
            None,
            "{}: a click outside left the select open",
            scene.name()
        );
        // Escape.
        let mut s = Session::new(scene.build(Lang::En, Theme::Light), window);
        assert!(open_one(&mut s));
        let msgs = s.tap(Key::Named(Named::Escape));
        s.deliver(msgs);
        assert_eq!(
            s.app.open_select,
            None,
            "{}: Escape left the select open",
            scene.name()
        );
        proved += 1;
    }
    assert_eq!(proved, 2);
}

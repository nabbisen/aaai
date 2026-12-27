//! RFC 110 — the three dialogs live inside snora's layout, and the keyboard and
//! the pointer treat them as modal. Written **red first** (handoff §1): each
//! test below failed on the tree before `view()` changed, and the logs are in
//! `.git-exclude/evidence/110-modal-overlay-consolidation/`.
//!
//! | Test | RFC 110 |
//! |---|---|
//! | `t1_…modal_dim` | §6 item 8 |
//! | `t2_…discard_is_hidden_again` | §6 item 4 (D1) |
//! | `t3_…theme_is_back` | §6 item 5 (D2) |
//! | `t4_…only_its_own_controls` | §0.9 row 10 |
//! | `t5_…no_page_message` | §0.9 row 11 |
//! | `t6_…key_table_is_silent` | §0.9 row 12 |
//! | `t7_…changes_only_that` | §0.9 row 13 |
//! | `t8_…focus_returns_to_the_opener` | §0.9 row 14 |
//! | `t9_…escape_and_outside_click_agree` | §6 item 6 |
//! | `t10_…pointer_is_contained` | §6 item 3a |
//!
//! Every key goes through [`Session::press`], which runs the interface first
//! and the subscription's key table only for what the widgets left `Ignored`,
//! as the runtime does. A press that may save runs under the scratch-home rule
//! (`cfg(test)` choke points record instead of writing).

use super::scenes::{Lang, Scene, THEMES, WINDOWS};
use super::session::{Control, Session};
use crate::app::Message;
use crate::i18n::LOCALE_OWNER;
use aaai::profile::prefs::Theme;
use iced::keyboard::{Key, Modifiers, key::Named};
use iced::{Point, Size};

const DIALOGS: [Scene; 3] = [
    Scene::SettingsDialog,
    Scene::HelpOverlay,
    Scene::UnsavedChangesDialog,
];
const TOL: f32 = 0.5;

fn esc() -> (Key, Modifiers) {
    (Key::Named(Named::Escape), Modifiers::empty())
}

/// The variant's name: `SelectOpenChanged(..)` → `SelectOpenChanged`.
fn name(m: &Message) -> String {
    let d = format!("{m:?}");
    d.split(['(', ' ', '{']).next().unwrap_or(&d).to_string()
}

fn is_noop(m: &Message) -> bool {
    matches!(m, Message::Noop)
}

fn deliver_with_tasks(s: &mut Session, messages: Vec<Message>) {
    for m in messages {
        s.run_known_task(m);
    }
}

fn same_stop(a: &Control, b: &Control) -> bool {
    a.label == b.label
        && (a.bounds.x - b.bounds.x).abs() < TOL
        && (a.bounds.y - b.bounds.y).abs() < TOL
        && (a.bounds.width - b.bounds.width).abs() < TOL
}

/// Tab from a fresh session until focus leaves or comes back to the first
/// stop; the controls it visited, in order.
fn visit_all(s: &mut Session) -> Vec<Control> {
    let limit = s.controls().len() + 2;
    let mut seen: Vec<Control> = Vec::new();
    for _ in 0..limit {
        s.press_tab(false);
        match s.focused() {
            None => break,
            Some(c) => {
                if seen.first().is_some_and(|f| same_stop(f, &c)) {
                    break;
                }
                seen.push(c);
            }
        }
    }
    seen
}

fn each_dialog_cell(mut f: impl FnMut(Scene, Lang, (&'static str, Theme), (&'static str, Size))) {
    for scene in DIALOGS {
        for lang in Lang::ALL {
            for theme in THEMES {
                for window in WINDOWS {
                    f(scene, lang, theme, window);
                }
            }
        }
    }
}

// ── T1 — §6 item 8 ────────────────────────────────────────────────────────

#[test]
fn t1_each_dialog_is_drawn_by_snora_with_its_modal_dim() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    each_dialog_cell(|scene, lang, (tn, theme), (wn, window)| {
        let mut s = Session::new(scene.build(lang, theme), window);
        let dims = s
            .named()
            .iter()
            .filter(|(id, _)| id.contains("snora-modal-dim"))
            .count();
        if dims != 1 {
            failures.push(format!(
                "{}/{}/{tn}/{wn}: {dims} `snora-modal-dim`, want exactly 1",
                scene.name(),
                lang.code()
            ));
        }
    });
    // The assertion is not vacuous: with no dialog there is no dim.
    let mut page = Session::new(
        Scene::MainDashboard.build(Lang::En, Theme::Light),
        WINDOWS[0].1,
    );
    let none = page
        .named()
        .iter()
        .filter(|(id, _)| id.contains("snora-modal-dim"))
        .count();
    rust_i18n::set_locale("en");
    assert_eq!(none, 0, "a page with no dialog must have no modal dim");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ── T2 — D1 ───────────────────────────────────────────────────────────────

#[test]
fn t2_escape_on_the_guard_leaves_discard_hidden_again() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut app = Scene::MainDashboard.build(Lang::En, Theme::Light);
    app.dirty = true;
    let _ = app.update(Message::BackToOpening);
    let _ = app.update(Message::NavGuardRevealDiscard);
    assert!(app.nav_guard_open && app.nav_guard_show_discard);

    let mut s = Session::new(app, WINDOWS[1].1);
    let (k, m) = esc();
    let msgs = s.press(k, m);
    s.deliver(msgs);
    assert!(!s.app.nav_guard_open, "Escape must close the guard");
    assert!(
        !s.app.nav_guard_show_discard,
        "Escape must hide the revealed discard action again (RFC 086's two-step)"
    );
    // And reopened, it starts hidden.
    let _ = s.app.update(Message::BackToOpening);
    assert!(s.app.nav_guard_open && !s.app.nav_guard_show_discard);
    rust_i18n::set_locale("en");
}

// ── T3 — D2 ───────────────────────────────────────────────────────────────

#[test]
fn t3_escape_in_settings_puts_the_previewed_theme_back() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut app = Scene::MainDashboard.build(Lang::En, Theme::Light);
    let before = app.theme;
    let _ = app.update(Message::OpenSettings);
    let _ = app.update(Message::SettingsThemeChanged(Theme::HighContrastDark));
    assert_eq!(app.theme, Theme::HighContrastDark, "the preview applies");

    let mut s = Session::new(app, WINDOWS[1].1);
    let (k, m) = esc();
    let msgs = s.press(k, m);
    s.deliver(msgs);
    assert!(!s.app.settings_open, "Escape must close Settings");
    assert_eq!(s.app.theme, before, "Escape is a cancel: the theme is back");
    assert_eq!(
        s.app.design_tokens,
        crate::design_tokens::tokens_for(&before, s.app.os_mode),
        "and so are the design tokens"
    );
    rust_i18n::set_locale("en");
}

// ── T4 — row 10 ───────────────────────────────────────────────────────────

#[test]
fn t4_tab_under_a_dialog_visits_only_its_own_controls() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    let mut behind_total = 0usize;
    each_dialog_cell(|scene, lang, (tn, theme), (wn, window)| {
        let page: Vec<Control> =
            Session::new(Scene::MainDashboard.build(lang, theme), window).controls();
        let mut s = Session::new(scene.build(lang, theme), window);
        let visited = visit_all(&mut s);
        let behind = visited
            .iter()
            .filter(|c| page.iter().any(|p| same_stop(p, c)))
            .count();
        behind_total += behind;
        if visited.is_empty() {
            failures.push(format!(
                "{}/{}/{tn}/{wn}: Tab visits nothing: the dialog has no stop",
                scene.name(),
                lang.code()
            ));
        }
        if behind != 0 {
            failures.push(format!(
                "{}/{}/{tn}/{wn}: Tab reaches {behind} control(s) of the page behind the dialog",
                scene.name(),
                lang.code()
            ));
        }
    });
    rust_i18n::set_locale("en");
    eprintln!("page-behind stops reached under a dialog: {behind_total}");
    assert!(
        failures.is_empty(),
        "{} problem(s):\n{}",
        failures.len(),
        failures
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

// ── T5 — row 11 ───────────────────────────────────────────────────────────

/// The messages a dialog's own controls may publish. Anything else is a page
/// message, which a press under a dialog must never deliver.
fn dialog_messages(scene: Scene) -> &'static [&'static str] {
    match scene {
        Scene::SettingsDialog => &[
            "SettingsLanguageChanged",
            "SettingsThemeChanged",
            "SettingsIgnoreDirAdd",
            "SettingsIgnoreDirEdit",
            "SettingsIgnoreDirRemove",
            "SaveSettings",
            "CloseSettings",
            "SelectOpenChanged",
            "CloseModals",
        ],
        Scene::HelpOverlay => &["CloseHelp", "ToggleHelp", "CloseModals"],
        Scene::UnsavedChangesDialog => &[
            "NavGuardCancel",
            "NavGuardRevealDiscard",
            "NavGuardDiscardAndLeave",
            "NavGuardSaveAndLeave",
            "CloseModals",
        ],
        _ => &[],
    }
}

#[test]
fn t5_a_press_under_a_dialog_delivers_no_page_message() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    let mut pressed = 0usize;
    for scene in DIALOGS {
        for (wn, window) in WINDOWS {
            let n = Session::new(scene.build(Lang::En, Theme::Light), window)
                .controls()
                .len();
            for i in 0..n {
                let mut s = Session::new(scene.build(Lang::En, Theme::Light), window);
                for _ in 0..=i {
                    s.press_tab(false);
                }
                let Some(before) = s.focused() else { continue };
                let msgs = s.tap(Key::Named(Named::Enter));
                pressed += 1;
                for m in &msgs {
                    let nm = name(m);
                    if !dialog_messages(scene).contains(&nm.as_str()) && !is_noop(m) {
                        failures.push(format!(
                            "{}/{wn}: Enter on {:?} published the page message {m:?}",
                            scene.name(),
                            before.label
                        ));
                    }
                }
            }
        }
    }
    rust_i18n::set_locale("en");
    eprintln!("{pressed} presses under dialogs");
    assert!(
        failures.is_empty(),
        "{} page message(s) delivered under a dialog:\n{}",
        failures.len(),
        failures
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

// ── T6 — row 12 ───────────────────────────────────────────────────────────

fn page_shortcuts() -> Vec<(&'static str, Key, Modifiers)> {
    let ctrl = Modifiers::CTRL;
    let c = |s: &str| Key::Character(s.into());
    vec![
        ("Ctrl+S", c("s"), ctrl),
        ("Ctrl+R", c("r"), ctrl),
        ("Ctrl+Z", c("z"), ctrl),
        ("Ctrl+Shift+Z", c("z"), ctrl | Modifiers::SHIFT),
        ("Ctrl+E", c("e"), ctrl),
        ("Ctrl+Enter", Key::Named(Named::Enter), ctrl),
        (
            "ArrowDown",
            Key::Named(Named::ArrowDown),
            Modifiers::empty(),
        ),
        ("ArrowUp", Key::Named(Named::ArrowUp), Modifiers::empty()),
        ("/", c("/"), Modifiers::empty()),
        ("?", c("?"), Modifiers::empty()),
        ("F6", Key::Named(Named::F6), Modifiers::empty()),
        ("Shift+F6", Key::Named(Named::F6), Modifiers::SHIFT),
    ]
}

#[test]
fn t6_the_page_key_table_is_silent_while_a_dialog_is_open() {
    use crate::app::subscription::page_key_message;
    // The table itself: every page shortcut answers with no dialog, and with
    // one open it answers nothing. Tab and Shift+Tab are in neither case: snora
    // answers them (0.77), and a table that answered them too would move focus
    // twice.
    let mut failures = Vec::new();
    for (label, key, mods) in page_shortcuts() {
        if is_noop(&page_key_message(&key, mods, false)) {
            failures.push(format!(
                "{label}: the table does not map it at all (no dialog)"
            ));
        }
        let under = page_key_message(&key, mods, true);
        if !is_noop(&under) {
            failures.push(format!(
                "{label}: with a dialog open it still publishes {under:?}"
            ));
        }
    }
    for mods in [Modifiers::empty(), Modifiers::SHIFT] {
        for dialog in [true, false] {
            let m = page_key_message(&Key::Named(Named::Tab), mods, dialog);
            if !is_noop(&m) {
                failures.push(format!(
                    "Tab with {mods:?} (dialog open: {dialog}) must be left to snora, got {m:?}"
                ));
            }
        }
    }
    // Escape is snora's under a dialog: the table must not also answer it.
    let m = page_key_message(&Key::Named(Named::Escape), Modifiers::empty(), true);
    if !is_noop(&m) {
        failures.push(format!(
            "Escape under a dialog must be left to snora, got {m:?}"
        ));
    }
    // And without one, Escape is still ours.
    if !matches!(
        page_key_message(&Key::Named(Named::Escape), Modifiers::empty(), false),
        Message::EscapeKey
    ) {
        failures.push("Escape with no dialog must still reach EscapeKey".into());
    }

    // The application's own choice: with each dialog open the subscription
    // asks the silent table; with none, the page's.
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    for scene in DIALOGS {
        let app = scene.build(Lang::En, Theme::Light);
        if !app.any_modal_open() {
            failures.push(format!("{}: any_modal_open() is false", scene.name()));
        }
        for (label, key, mods) in page_shortcuts() {
            let ev = iced::keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: iced::keyboard::key::Physical::Unidentified(
                    iced::keyboard::key::NativeCode::Unidentified,
                ),
                location: iced::keyboard::Location::Standard,
                modifiers: mods,
                repeat: false,
                text: None,
            };
            let m = app.subscription_key_event(ev);
            if !is_noop(&m) {
                failures.push(format!(
                    "{}: {label} publishes {m:?} through the subscription",
                    scene.name()
                ));
            }
        }
    }
    assert!(
        !Scene::MainDashboard
            .build(Lang::En, Theme::Light)
            .any_modal_open(),
        "no dialog is open on the dashboard"
    );
    rust_i18n::set_locale("en");
    assert!(
        failures.is_empty(),
        "{} problem(s):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

// ── T7 — row 13 ───────────────────────────────────────────────────────────

#[test]
fn t7_escape_with_a_dialog_open_closes_it_and_changes_nothing_else() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    for scene in DIALOGS {
        let mut app = scene.build(Lang::En, Theme::Light);
        let _ = app.update(Message::SelectEntry(0));
        let selected = app.selected_index;
        assert!(
            selected.is_some(),
            "{}: the fixture selects an entry",
            scene.name()
        );
        let dirty = app.dirty;
        let mut s = Session::new(app, WINDOWS[1].1);
        let (k, m) = esc();
        let msgs = s.press(k, m);
        s.deliver(msgs);
        if s.app.any_modal_open() {
            failures.push(format!("{}: Escape did not close the dialog", scene.name()));
        }
        if s.app.selected_index != selected {
            failures.push(format!(
                "{}: Escape also changed the selection {selected:?} -> {:?}",
                scene.name(),
                s.app.selected_index
            ));
        }
        if s.app.dirty != dirty {
            failures.push(format!("{}: Escape also changed `dirty`", scene.name()));
        }
    }
    // With no dialog, Escape is still the page's: it deselects.
    let mut app = Scene::MainPendingSelected.build(Lang::En, Theme::Light);
    assert!(app.selected_index.is_some());
    let _ = &mut app;
    let mut s = Session::new(app, WINDOWS[1].1);
    let (k, m) = esc();
    let msgs = s.press(k, m);
    s.deliver(msgs);
    if s.app.selected_index.is_some() {
        failures.push("no dialog: Escape no longer deselects the entry".into());
    }
    rust_i18n::set_locale("en");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ── T8 — row 14 ───────────────────────────────────────────────────────────

/// Tab to the stop whose text contains `label`; the session left on it.
fn tab_to(s: &mut Session, label: &str) {
    let n = s.controls().len();
    for _ in 0..n {
        s.press_tab(false);
        if s.focused().is_some_and(|c| c.label.contains(label)) {
            return;
        }
    }
    panic!("no Tab stop with {label:?}");
}

fn press_enter_and_run(s: &mut Session) {
    let msgs = s.tap(Key::Named(Named::Enter));
    deliver_with_tasks(s, msgs);
}

fn press_escape_and_run(s: &mut Session) {
    let (k, m) = esc();
    let msgs = s.press(k, m);
    deliver_with_tasks(s, msgs);
}

#[test]
fn t8_closing_a_dialog_puts_focus_back_on_the_control_that_opened_it() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    for (opener, dirty, dialog_open) in [
        (
            "Settings",
            false,
            (|a: &crate::app::App| a.settings_open) as fn(&_) -> bool,
        ),
        ("Help", false, |a| a.help_open),
        ("Open", true, |a| a.nav_guard_open),
    ] {
        let mut app = Scene::MainDashboard.build(Lang::En, Theme::Light);
        app.dirty = dirty;
        let mut s = Session::new(app, WINDOWS[1].1);
        tab_to(&mut s, opener);
        press_enter_and_run(&mut s);
        if !dialog_open(&s.app) {
            failures.push(format!("{opener}: Enter did not open its dialog"));
            continue;
        }
        press_escape_and_run(&mut s);
        if dialog_open(&s.app) {
            failures.push(format!("{opener}: Escape did not close its dialog"));
            continue;
        }
        let now = s.focused().map(|c| c.label);
        if !now.as_deref().is_some_and(|l| l.contains(opener)) {
            failures.push(format!(
                "{opener}: after Escape, focus is on {now:?}, not back on the opener"
            ));
        }
    }
    rust_i18n::set_locale("en");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ── T9 — §6 item 6 ────────────────────────────────────────────────────────

/// Everything a dismissal can touch, as one comparable string.
fn state_after_dismissal(app: &crate::app::App) -> String {
    format!(
        "settings_open={} help_open={} nav_guard_open={} show_discard={} theme={:?} \
         tokens_match_theme={} selected={:?} dirty={} prefs_theme={:?} open_select={:?}",
        app.settings_open,
        app.help_open,
        app.nav_guard_open,
        app.nav_guard_show_discard,
        app.theme,
        app.design_tokens == crate::design_tokens::tokens_for(&app.theme, app.os_mode),
        app.selected_index,
        app.dirty,
        app.prefs.theme,
        app.open_select,
    )
}

/// The dialog scene, with the state a dismissal has real work to undo.
fn dismissable(scene: Scene) -> crate::app::App {
    let mut app = scene.build(Lang::En, Theme::Light);
    match scene {
        Scene::SettingsDialog => {
            let _ = app.update(Message::SettingsThemeChanged(Theme::HighContrastDark));
        }
        Scene::UnsavedChangesDialog => {
            let _ = app.update(Message::NavGuardRevealDiscard);
        }
        _ => {}
    }
    app
}

#[test]
fn t9_escape_and_a_click_outside_leave_identical_state() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    for scene in DIALOGS {
        for (wn, window) in WINDOWS {
            let mut by_key = Session::new(dismissable(scene), window);
            let (k, m) = esc();
            let msgs = by_key.press(k, m);
            by_key.deliver(msgs);

            let mut by_click = Session::new(dismissable(scene), window);
            let msgs = by_click.click_at(Point::new(3.0, 3.0));
            by_click.deliver(msgs);

            let (a, b) = (
                state_after_dismissal(&by_key.app),
                state_after_dismissal(&by_click.app),
            );
            if by_key.app.any_modal_open() || by_click.app.any_modal_open() {
                failures.push(format!(
                    "{}/{wn}: a dismissal left a dialog open (key: {a}; click: {b})",
                    scene.name()
                ));
            } else if a != b {
                failures.push(format!(
                    "{}/{wn}: Escape and a click outside differ\n   escape: {a}\n   click:  {b}",
                    scene.name()
                ));
            }
        }
    }
    rust_i18n::set_locale("en");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ── T10 — §6 item 3a ──────────────────────────────────────────────────────

fn is_close(m: &Message) -> bool {
    matches!(
        m,
        Message::CloseModals
            | Message::CloseSettings
            | Message::CloseHelp
            | Message::NavGuardCancel
            | Message::Noop
    )
}

#[test]
fn t10_a_click_does_not_pass_through_a_dialog_or_its_backdrop() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    for scene in DIALOGS {
        for (wn, window) in WINDOWS {
            // (b) A click on the backdrop, over a control of the page, reaches
            // only the dismissal, never that control.
            let page: Vec<Control> =
                Session::new(Scene::MainDashboard.build(Lang::En, Theme::Light), window).controls();
            let page_buttons: Vec<&Control> = page
                .iter()
                .filter(|c| !c.text_field && c.bounds.width > 20.0)
                .collect();
            let dialog_stops: Vec<Control> =
                Session::new(scene.build(Lang::En, Theme::Light), window).controls();
            for p in page_buttons.iter().take(6) {
                let at = Point::new(
                    p.bounds.x + p.bounds.width / 2.0,
                    p.bounds.y + p.bounds.height / 2.0,
                );
                // Skip a point that lies on the dialog itself.
                if dialog_stops.iter().any(|d| {
                    !page.iter().any(|q| same_stop(q, d))
                        && at.x >= d.bounds.x
                        && at.x <= d.bounds.x + d.bounds.width
                        && at.y >= d.bounds.y
                        && at.y <= d.bounds.y + d.bounds.height
                }) {
                    continue;
                }
                let mut s = Session::new(scene.build(Lang::En, Theme::Light), window);
                let msgs = s.click_at(at);
                for m in msgs.iter().filter(|m| !is_close(m)) {
                    failures.push(format!(
                        "{}/{wn}: a click on the backdrop over {:?} reached it: {m:?}",
                        scene.name(),
                        p.label
                    ));
                }
            }
            // (a0) A click on the dialog's own title text (inside the card, on
            // nothing that takes a click) does not dismiss it. On the
            // hand-rolled overlays it fell through to the backdrop behind
            // and closed the dialog (seen in a real window, RFC 110 §6 3a).
            {
                let title = match scene {
                    Scene::SettingsDialog => "Settings",
                    Scene::HelpOverlay => "Keyboard Shortcuts",
                    _ => "Unsaved Changes",
                };
                let mut app = scene.build(Lang::En, Theme::Light);
                app.window_resized(window);
                let mut sim = super::simulator(&app, window);
                let found = super::probe::collect(&mut sim)
                    .into_iter()
                    .filter(|t| matches!(&t.kind, super::probe::Kind::Text(c) if c == title))
                    .map(|t| t.bounds)
                    .min_by(|a, b| a.y.total_cmp(&b.y));
                drop(sim);
                match found {
                    None => failures.push(format!(
                        "{}/{wn}: the dialog's title {title:?} was not found",
                        scene.name()
                    )),
                    Some(r) => {
                        let mut s = Session::new(app, window);
                        let msgs =
                            s.click_at(Point::new(r.x + r.width / 2.0, r.y + r.height / 2.0));
                        if msgs.iter().any(|m| !is_noop(m)) {
                            failures.push(format!(
                                "{}/{wn}: a click on the dialog's own title published {msgs:?}",
                                scene.name()
                            ));
                        }
                    }
                }
            }
            // (a) A click on the dialog's own padding does not dismiss it.
            let own: Vec<&Control> = dialog_stops
                .iter()
                .filter(|d| !page.iter().any(|q| same_stop(q, d)))
                .collect();
            if let (Some(minx), Some(miny)) = (
                own.iter().map(|c| c.bounds.x).reduce(f32::min),
                own.iter().map(|c| c.bounds.y).reduce(f32::min),
            ) {
                let mut s = Session::new(scene.build(Lang::En, Theme::Light), window);
                let msgs = s.click_at(Point::new(minx - 2.0, miny - 2.0));
                if msgs.iter().any(|m| !is_noop(m)) {
                    failures.push(format!(
                        "{}/{wn}: a click on the dialog's own padding published {msgs:?}",
                        scene.name()
                    ));
                }
            }
        }
    }
    rust_i18n::set_locale("en");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ── What changed for a select inside Settings (handoff report item) ───────

/// With Settings' theme drop-down open, ↓ ↑ Home End go to the drop-down. Before
/// RFC 110 an event the drop-down left `Ignored` also reached the page's key
/// table, where ↓ and ↑ are `SelectNext` / `SelectPrev`: the file list behind the
/// dialog moved while the user was choosing a theme. Now the table is silent.
#[test]
fn t11_arrow_keys_in_an_open_settings_select_never_reach_the_page_behind() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new(
        Scene::SettingsDialog.build(Lang::En, Theme::Light),
        WINDOWS[1].1,
    );
    let _ = s.app.update(Message::SelectOpenChanged(
        crate::app::SelectId::SettingsTheme,
        true,
    ));
    s.settle();
    let mut leaked = Vec::new();
    for key in [
        Named::ArrowDown,
        Named::ArrowUp,
        Named::Home,
        Named::End,
        Named::ArrowDown,
    ] {
        let msgs = s.press(Key::Named(key), Modifiers::empty());
        eprintln!("T11 {key:?} -> {msgs:?}");
        leaked.extend(
            msgs.iter()
                .filter(|m| matches!(m, Message::SelectNext | Message::SelectPrev))
                .map(|m| format!("{key:?} -> {m:?}")),
        );
    }
    rust_i18n::set_locale("en");
    assert!(
        leaked.is_empty(),
        "arrow keys reached the page behind: {leaked:?}"
    );
}

// ── T12 — review 106 item 5: a dialog names its first focus ───────────────

/// Settings opens on its first control (the theme drop-down) and Help on
/// *Close*, each by a named id and a focus task, as the unsaved-changes dialog
/// does for *Stay here* (B4). iced carries focus over **by position**, so
/// without a task the landing spot is whatever sits where the opener was
/// (Settings opened with the ring on *Cancel*).
#[test]
fn t12_a_dialog_opens_on_its_named_first_control() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    for (opener, first) in [("Settings", "Light"), ("Help", "Close")] {
        for (wn, window) in WINDOWS {
            let mut s = Session::new(Scene::MainDashboard.build(Lang::En, Theme::Light), window);
            tab_to(&mut s, opener);
            press_enter_and_run(&mut s);
            let now = s.focused().map(|c| c.label);
            if !now.as_deref().is_some_and(|l| l.contains(first)) {
                failures.push(format!(
                    "{opener}/{wn}: opened with focus on {now:?}, want the {first:?} control"
                ));
            }
        }
    }
    rust_i18n::set_locale("en");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

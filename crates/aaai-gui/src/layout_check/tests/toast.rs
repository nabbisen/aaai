//! RFC 115 §S2b D — a standing error is part of the layout, not an overlay.
//!
//! *Nothing that stays until the reader acts may cover anything.* An error
//! stands as a snora notice in a region at the top of the body, on every
//! screen (`App::error_region`). These checks hold that at level 2, comparing
//! rectangles from the headless tree and never pictures:
//!
//! 1. the region covers nothing and is covered by nothing;
//! 2. two notices do not overlap each other;
//! 3. Tab reaches each notice's `×`, and after the focused one is dismissed a
//!    control has focus (snora's RFC-120 moves it; we assert that, we do not
//!    build our own).

use super::probe::{self, Kind};
use super::scenes::{Lang, Scene, THEMES, WINDOWS};
use super::session::Session;
use crate::app::view::ERROR_REGION_ID;
use crate::app::{App, Message};
use crate::i18n::LOCALE_OWNER;
use iced::keyboard::{Key, Modifiers, key::Named};
use iced::{Rectangle, Size};

fn overlaps(a: Rectangle, b: Rectangle) -> bool {
    a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
}

/// Stand the two errors the handoff names — a failed re-run and a failed save
/// — on an `App`, through the messages the application itself handles.
pub(super) fn stand_two_errors(app: &mut App) {
    let _ = app.update(Message::RerunDiffReady(Err(
        "[AAAI-ROOT-UNAVAILABLE] Select a physical directory".into(),
    )));
    app.definition
        .get_or_insert_with(aaai::AuditDefinition::new_empty);
    app.definition_path = "/dev/null/audit.yaml".into();
    let _ = app.update(Message::SaveDefinition);
    assert_eq!(app.errors.len(), 2, "both errors stand");
    assert!(app.toasts.is_empty(), "and neither is a toast");
}

/// Everything wrong with one cell: what lies on the region that is not a
/// notice's own, and any two notices that overlap.
fn region_problems(app: App, window: Size) -> Vec<String> {
    let notice_texts: Vec<String> = app
        .errors
        .iter()
        .flat_map(|e| [e.title.clone(), e.body.clone()])
        .collect();
    let mut s = Session::new(app, window);
    let named = s.named();
    let Some(region) = named
        .iter()
        .find(|(n, _)| n.contains(ERROR_REGION_ID))
        .map(|(_, r)| *r)
    else {
        return vec!["no error region in the tree".into()];
    };

    let mut out = Vec::new();
    // Controls: the notices' own `×` and nothing else.
    for c in s.controls() {
        if overlaps(c.bounds, region) && c.label != "×" {
            out.push(format!(
                "control {:?} at {:?} lies on the region",
                c.label, c.bounds
            ));
        }
    }
    // Texts: the notices' own, and nothing else; and no two of them overlap.
    let mut sim = super::simulator(&s.app, window);
    let seen = probe::collect(&mut sim);
    drop(sim);
    let mut own: Vec<(String, Rectangle)> = Vec::new();
    for t in &seen {
        let Kind::Text(content) = &t.kind else {
            continue;
        };
        if t.bounds.width <= 0.0 || !overlaps(t.bounds, region) {
            continue;
        }
        if notice_texts.contains(content) {
            own.push((content.clone(), t.bounds));
        } else if content != "×" {
            out.push(format!(
                "text {content:?} at {:?} lies on the region",
                t.bounds
            ));
        }
    }
    for (i, (a, ar)) in own.iter().enumerate() {
        for (b, br) in &own[i + 1..] {
            if overlaps(*ar, *br) {
                out.push(format!("notice text {a:?} overlaps {b:?}"));
            }
        }
    }
    // At its bound the region scrolls (RFC 115 §S2b step 7): the newest notice
    // is shown, the rest are reached by scrolling, which the matrix's
    // reachability check holds. Below its bound every text is on it.
    let bound = crate::app::panes::error_region_max_h(window.height);
    if region.height > bound + probe::TOL {
        out.push(format!(
            "the region is {} px tall, over its bound of {bound}",
            region.height
        ));
    }
    let at_bound = region.height + probe::TOL >= bound;
    if at_bound {
        if own.is_empty() {
            out.push("the region is at its bound and shows no notice text".into());
        }
    } else if own.len() != notice_texts.len() {
        out.push(format!(
            "{} of the notices' {} texts are on the region",
            own.len(),
            notice_texts.len()
        ));
    }
    out
}

/// §S2b D, level 2: with two errors standing, in every language, size and
/// theme, on Main **and on Opening**, the region covers nothing, and nothing
/// covers it.
#[test]
fn standing_errors_are_in_the_layout_and_cover_nothing() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    for scene in [Scene::MainTwoErrors, Scene::OpeningEmpty] {
        for lang in Lang::ALL {
            for (tn, theme) in THEMES {
                for (wn, window) in WINDOWS {
                    let mut app = scene.build(lang, theme);
                    app.window_resized(window);
                    if app.errors.is_empty() {
                        stand_two_errors(&mut app);
                    }
                    for p in region_problems(app, window) {
                        failures.push(format!("{}/{}/{tn}/{wn}: {p}", scene.name(), lang.code()));
                    }
                }
            }
        }
    }
    rust_i18n::set_locale("en");
    assert!(
        failures.is_empty(),
        "{} problem(s):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

fn tab() -> Message {
    Message::Traverse(Key::Named(Named::Tab), Modifiers::empty())
}

/// §S2b D, level 2: Tab reaches each notice's `×`; dismissing the focused one
/// removes it and leaves a control focused.
#[test]
fn tab_reaches_each_notice_close_and_dismissing_one_leaves_focus_on_a_control() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let window = WINDOWS[1].1;
    let mut app = Scene::MainTwoErrors.build(Lang::En, THEMES[0].1);
    app.window_resized(window);
    let mut s = Session::new(app, window);
    let region = s
        .named()
        .into_iter()
        .find(|(n, _)| n.contains(ERROR_REGION_ID))
        .map(|(_, r)| r)
        .expect("the error region");
    let in_region = |c: &super::session::Control| {
        c.bounds.y >= region.y - 0.5
            && c.bounds.y + c.bounds.height <= region.y + region.height + 0.5
    };

    // Two Tabs reach the two closes, in reading order.
    let mut reached = Vec::new();
    for _ in 0..2 {
        s.run_known_task(tab());
        let f = s.focused().expect("Tab focuses a control");
        assert!(
            in_region(&f) && f.label == "×",
            "Tab stops on a close, not {:?}",
            f.label
        );
        reached.push(f.bounds);
    }
    assert!(
        (reached[0].y - reached[1].y).abs() > 1.0,
        "the two Tabs reached two different closes"
    );

    // Dismiss the focused (second) one with Enter.
    let before = s.app.errors.len();
    let messages = s.press(Key::Named(Named::Enter), Modifiers::empty());
    assert!(
        messages
            .iter()
            .any(|m| matches!(m, Message::DismissError(_))),
        "Enter on a close publishes its dismissal; got {messages:?}"
    );
    s.deliver(messages);
    assert_eq!(s.app.errors.len(), before - 1, "one notice is gone");
    assert!(
        s.focused().is_some(),
        "after the focused notice is dismissed, a control has focus"
    );
    rust_i18n::set_locale("en");
}

/// §S2b D: *an error appearing does not move focus.* An error can arrive while
/// focus is on any control, not only on the one that caused it (a re-run
/// finishes later). iced carries focus by the control's place in the tree, so
/// the region's slot must come first whether or not an error stands; this puts
/// an error up while an **unnamed** control (one `keeps_focus` does not cover)
/// is focused and asserts the same control is still focused.
#[test]
fn an_error_appearing_does_not_move_focus() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let window = WINDOWS[1].1;
    let mut app = Scene::MainPendingSelected.build(Lang::En, THEMES[0].1);
    app.window_resized(window);
    let mut s = Session::new(app, window);
    let is_unnamed = |c: &super::session::Control| {
        c.id.as_ref()
            .is_none_or(|i| !format!("{i:?}").contains("Custom"))
    };
    let mut target = None;
    for _ in 0..80 {
        s.run_known_task(tab());
        if let Some(f) = s.focused()
            && is_unnamed(&f)
            && f.text_field
        {
            target = Some(f);
            break;
        }
    }
    let target = target.expect("Tab reaches an unnamed text field in the inspector");
    // A save that fails touches nothing but the error list.
    s.app
        .definition
        .get_or_insert_with(aaai::AuditDefinition::new_empty);
    s.app.definition_path = "/dev/null/audit.yaml".into();
    let _ = s.app.update(Message::SaveDefinition);
    s.settle();
    assert_eq!(s.app.errors.len(), 1);
    let after = s.focused();
    assert!(
        after.as_ref().is_some_and(|a| a.label == target.label
            && a.text_field
            && (a.bounds.x - target.bounds.x).abs() < 0.5),
        "focus was on {:?} and is now on {after:?}",
        target.label
    );
    rust_i18n::set_locale("en");
}

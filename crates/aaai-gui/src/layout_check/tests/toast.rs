//! RFC 115 §S2b D — where a standing error toast stands.
//!
//! With an error toast standing (an error toast stays until it is dismissed),
//! **no interactive control and no status label of the page lies under the
//! toast stack**: a keyboard user can Tab onto a covered control (WCAG 2.4.11,
//! *Focus Not Obscured*), and a covered status is a status nobody reads. The
//! check compares rectangles from the headless tree, not pictures.

use super::probe::{self, Kind};
use super::scenes::{Lang, Scene, THEMES, WINDOWS};
use super::session::Session;
use crate::app::Message;
use crate::i18n::LOCALE_OWNER;
use iced::{Rectangle, Size};
use snora::{Toast, ToastIntent};

/// The Main scenes a toast can stand over.
const MAIN_SCENES: [Scene; 6] = [
    Scene::MainDashboard,
    Scene::MainPendingSelected,
    Scene::MainLineMatchSelected,
    Scene::MainTemplateOpen,
    Scene::MainLineRuleEditing,
    Scene::MainRegexTarget,
];

/// What the toast says: a title and a two-line body with a hint, as
/// `push_toast_with_hint` builds it (the longest shape the application pushes).
fn error_toast(lang: Lang) -> (String, String) {
    match lang {
        Lang::En => (
            "Could not re-run the audit".into(),
            "The older folder could not be read.\n\n💡 Check that the folder still exists.".into(),
        ),
        Lang::Ja => (
            "監査を再実行できませんでした".into(),
            "古いフォルダを読み取れませんでした。\n\n💡 フォルダがまだ存在するか確認してください。"
                .into(),
        ),
    }
}

fn overlaps(a: Rectangle, b: Rectangle) -> bool {
    a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
}

/// Everything on the page that lies under the toast stack, for one cell. The
/// page is read **without** the toast and the stack's rectangle **with** it, so
/// the toast's own texts and close button are never mistaken for the page's.
/// Each finding carries `true` when it does not scroll: what scrolls can be
/// moved from under a toast, what does not cannot.
pub(super) fn covered_by_toasts(
    scene: Scene,
    lang: Lang,
    theme: aaai::profile::prefs::Theme,
    window: Size,
) -> Vec<(bool, String)> {
    // The page alone.
    let mut page = Session::new(scene.build(lang, theme), window);
    let controls = page.controls();
    let mut sim = super::simulator(&page.app, window);
    let seen = probe::collect(&mut sim);
    drop(sim);

    // The same page with an error toast standing.
    let mut app = scene.build(lang, theme);
    let (title, body) = error_toast(lang);
    let id = app.toast_id;
    app.toast_id += 1;
    app.toasts.push(Toast::new(
        id,
        ToastIntent::Error,
        title,
        body,
        Message::DismissToast(id),
    ));
    let mut with = Session::new(app, window);
    // The stack's own id covers the whole window; each toast is `snora-toast-N`.
    let toasts: Vec<Rectangle> = with
        .named()
        .into_iter()
        .filter(|(n, _)| {
            n.split("snora-toast-").nth(1).is_some_and(|rest| {
                rest.trim_start_matches(|c: char| c.is_ascii_digit())
                    .starts_with('"')
                    && !rest.starts_with('"')
            })
        })
        .map(|(_, r)| r)
        .collect();
    let Some(stack) = toasts.iter().copied().reduce(|a, b| {
        let x = a.x.min(b.x);
        let y = a.y.min(b.y);
        Rectangle {
            x,
            y,
            width: (a.x + a.width).max(b.x + b.width) - x,
            height: (a.y + a.height).max(b.y + b.height) - y,
        }
    }) else {
        return vec![(true, "no `snora-toast-N` in the tree".into())];
    };

    let scrollables: Vec<Rectangle> = seen
        .iter()
        .filter(|x| matches!(x.kind, Kind::Scrollable { .. }))
        .map(|x| x.bounds)
        .collect();
    let inside = |t: Rectangle, r: &Rectangle| {
        t.x >= r.x - 0.5
            && t.y >= r.y - 0.5
            && t.x + t.width <= r.x + r.width + 0.5
            && t.y + t.height <= r.y + r.height + 0.5
    };
    let fixed = |t: Rectangle| !scrollables.iter().any(|r| inside(t, r));

    let mut out: Vec<(bool, String)> = Vec::new();
    for c in controls {
        if overlaps(c.bounds, stack) {
            out.push((
                fixed(c.bounds),
                format!("control {:?} at {:?}", c.label, c.bounds),
            ));
        }
    }
    for t in &seen {
        let Kind::Text(content) = &t.kind else {
            continue;
        };
        if t.bounds.width > 0.0 && overlaps(t.bounds, stack) {
            out.push((
                fixed(t.bounds),
                format!("status {content:?} at {:?}", t.bounds),
            ));
        }
    }
    out
}

#[test]
fn a_standing_error_toast_covers_no_control_and_no_status() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    for scene in MAIN_SCENES {
        for lang in Lang::ALL {
            for (tn, theme) in THEMES {
                for (wn, window) in WINDOWS {
                    for (fixed, hit) in covered_by_toasts(scene, lang, theme, window) {
                        if !fixed {
                            continue;
                        }
                        failures.push(format!(
                            "{}/{}/{tn}/{wn}: under the toast stack: {hit}",
                            scene.name(),
                            lang.code()
                        ));
                    }
                }
            }
        }
    }
    rust_i18n::set_locale("en");
    assert!(
        failures.is_empty(),
        "{} thing(s) lie under a standing error toast:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

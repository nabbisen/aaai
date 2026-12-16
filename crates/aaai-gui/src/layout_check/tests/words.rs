//! RFC 115 §S2b I and G, the two checks that read what the screen *says* and
//! how the file tree *lays out its marks*, rather than what collapses.

use super::probe::{self, Kind};
use super::scenes::{Lang, Scene, THEMES, WINDOWS};
use super::session::Session;
use crate::app::Message;
use crate::i18n::LOCALE_OWNER;
use crate::util::StrategyKind;
use crate::views::main_view::{STATUS_MARK_ID, STATUS_MARK_W};

/// The explanation's locale key for each strategy (RFC 115 §S2b I).
const STRATEGIES: [(StrategyKind, &str); 5] = [
    (StrategyKind::None, "inspector.strategy_none_desc"),
    (StrategyKind::Checksum, "inspector.strategy_checksum_desc"),
    (StrategyKind::LineMatch, "inspector.strategy_linematch_desc"),
    (StrategyKind::Regex, "inspector.strategy_regex_desc"),
    (StrategyKind::Exact, "inspector.strategy_exact_desc"),
];

/// §S2b I: in Japanese, the inspector explains each strategy in the words of
/// `ja.yaml`, not in an English sentence compiled into the library. English is
/// the baseline: its text is `en.yaml`'s.
#[test]
fn the_inspector_explains_each_strategy_in_the_locale_files_words() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    for lang in Lang::ALL {
        for (kind, key) in STRATEGIES {
            let mut app = Scene::MainPendingSelected.build(lang, THEMES[0].1);
            let _ = app.update(Message::StrategySelected(kind));
            let size = WINDOWS[1].1;
            let mut s = Session::new(app, size);
            let mut sim = super::simulator(&s.app, size);
            let texts: Vec<String> = probe::collect(&mut sim)
                .into_iter()
                .filter_map(|x| match x.kind {
                    Kind::Text(t) => Some(t),
                    _ => None,
                })
                .collect();
            drop(sim);
            let _ = &mut s;

            rust_i18n::set_locale(lang.code());
            let want = rust_i18n::t!(key).to_string();
            if want == key {
                failures.push(format!(
                    "{}: `{key}` is not in the locale file",
                    lang.code()
                ));
                continue;
            }
            if lang == Lang::Ja && want.is_ascii() {
                failures.push(format!("ja: `{key}` is English: {want:?}"));
            }
            if !texts.contains(&want) {
                failures.push(format!(
                    "{}: {kind:?}: the inspector does not show {want:?}",
                    lang.code()
                ));
            }
        }
    }
    rust_i18n::set_locale("en");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// What a system face may add to the widest bundled mark before the column
/// would starve it, in logical pixels.
const MARK_MARGIN: f32 = 8.0;

/// §S2b G: every file-tree row's status-mark column has the same fixed width,
/// the named constant, in every Main cell that has a tree. It holds whatever
/// font the user has, which is why the test needs no font of its own.
#[test]
fn every_status_mark_column_has_the_same_fixed_width() {
    let _owner = LOCALE_OWNER.lock().unwrap_or_else(|e| e.into_inner());
    let mut failures = Vec::new();
    let mut seen_columns = 0;
    let mut widest = 0.0_f32;
    for scene in [Scene::MainDashboard, Scene::MainPendingSelected] {
        for lang in Lang::ALL {
            for (tn, theme) in THEMES {
                for (wn, window) in WINDOWS {
                    let mut s = Session::new(scene.build(lang, theme), window);
                    let columns: Vec<_> = s
                        .named()
                        .into_iter()
                        .filter(|(n, _)| n.contains(STATUS_MARK_ID))
                        .collect();
                    if columns.is_empty() {
                        failures.push(format!(
                            "{}/{}/{tn}/{wn}: no status-mark column in the tree",
                            scene.name(),
                            lang.code()
                        ));
                    }
                    let mut sim = super::simulator(&s.app, window);
                    let marks: Vec<_> = probe::collect(&mut sim);
                    drop(sim);
                    for (_, r) in columns {
                        seen_columns += 1;
                        // The column is wider than the widest mark the bundled
                        // faces draw, by a margin for a wider system face.
                        for m in marks.iter().filter(|m| {
                            matches!(&m.kind, Kind::Text(t) if ["✓", "⚠", "✗", "!", "—"].contains(&t.as_str()))
                                && m.bounds.x >= r.x - probe::TOL
                                && m.bounds.y >= r.y - probe::TOL
                                && m.bounds.x + m.bounds.width <= r.x + r.width + probe::TOL
                                && m.bounds.y + m.bounds.height <= r.y + r.height + probe::TOL
                        }) {
                            widest = widest.max(m.bounds.width);
                        }
                        if (r.width - STATUS_MARK_W).abs() > probe::TOL {
                            failures.push(format!(
                                "{}/{}/{tn}/{wn}: a mark column is {:.1} px wide, not {STATUS_MARK_W}",
                                scene.name(),
                                lang.code(),
                                r.width
                            ));
                        }
                    }
                }
            }
        }
    }
    rust_i18n::set_locale("en");
    assert!(seen_columns > 0, "the check saw no columns at all");
    assert!(
        widest > 0.0 && widest + MARK_MARGIN <= STATUS_MARK_W,
        "the widest mark the bundled faces draw is {widest:.1} px; the column is {STATUS_MARK_W} px, \
         which leaves less than the {MARK_MARGIN} px margin for a wider system face"
    );
    assert!(
        failures.is_empty(),
        "{} problem(s):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

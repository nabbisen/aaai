//! The screens the harness renders, each in a state that exercises it, and
//! the axes it renders them across (RFC 106 Unit A §A3).
//!
//! Every `App` here comes from [`App::with_state`] with explicit state, never
//! from disk (gate S1). Nothing in this module touches a file.

use crate::app::{App, Message, Screen};
use crate::util::StrategyKind;
use aaai::{
    AuditDefinition, AuditEntry, AuditStatus, AuditStrategy, DiffEntry, DiffStats, DiffType,
    IgnoreRules,
    config::definition::{LineAction, LineRule},
    profile::prefs::{Theme as AppTheme, UserPrefs},
    profile::store::{AuditProfile, ProfileStore},
};
use iced::Size;

// ── Axes ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Lang {
    En,
    Ja,
}

impl Lang {
    pub(super) const ALL: [Lang; 2] = [Lang::En, Lang::Ja];
    pub(super) fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ja => "ja",
        }
    }
}

/// The four concrete presets. `Theme::System` is not an axis value: it
/// resolves to one of these (RFC 116 §S2) and so adds no layout of its own.
pub(super) const THEMES: [(&str, AppTheme); 4] = [
    ("light", AppTheme::Light),
    ("dark", AppTheme::Dark),
    ("hc-light", AppTheme::HighContrastLight),
    ("hc-dark", AppTheme::HighContrastDark),
];

/// The smallest window is the application's enforced minimum
/// (`app::panes::MIN_WINDOW`, RFC 115 §S2b step 7), the one constant that
/// `main.rs` hands to the window system: what the matrix proves clean is what a
/// reader can reach. 1280 × 720 is the size the application opens at (§S0).
/// RFC 099 T8's "800 × 550 is usable" is superseded.
pub(super) const WINDOWS: [(&str, Size); 2] = [
    ("minimum", crate::app::panes::MIN_WINDOW),
    ("1280x720", Size::new(1280.0, 720.0)),
];

/// One value of the text-size axis: a name for the cell id, and what to do to
/// the `App` to select it.
#[derive(Debug, Clone, Copy)]
pub(super) struct TextSize {
    pub(super) name: &'static str,
    pub(super) apply: fn(&mut App),
}

/// The text-size axis. One entry until RFC 115 §S3 adds the user's text-size
/// choice; the axis exists now so that adding values is one line, and so that
/// every cell id already carries it.
pub(super) const TEXT_SIZES: [TextSize; 1] = [TextSize {
    name: "default",
    apply: |_| {},
}];

// ── Screens ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Scene {
    /// Opening, nothing chosen, no recent projects.
    OpeningEmpty,
    /// Opening with a recent project whose paths are long (RFC 115 finding A).
    OpeningRecentLongPath,
    /// Opening with both folders chosen (RFC 115 §S2b H): each folder's card
    /// shows its path beside a *Change folder* button. No other scene had a
    /// folder chosen, so the matrix never saw that state.
    OpeningFoldersChosen,
    /// Main with two standing errors (RFC 115 §S2b D): the notices above the
    /// screen's content, Japanese the longest.
    MainTwoErrors,
    /// Main, an audit result, nothing selected: the Dashboard fills the middle.
    MainDashboard,
    /// Main, a Pending entry selected, and the status legend open: the legend
    /// is drawn inline under the filter bar, so this is the tallest the
    /// chrome above the panes gets (RFC 115 §S2b step 7 measures the minimum
    /// height with it).
    MainLegendOpen,
    /// Main, a Pending entry selected: diff view and inspector.
    MainPendingSelected,
    /// Main, an approved `LineMatch` entry selected: the richest inspector.
    MainLineMatchSelected,
    /// Main, a Pending entry, "More options" open: the template select.
    MainTemplateOpen,
    /// Main, the `LineMatch` entry with its first rule open for editing: the
    /// rule's action select.
    MainLineRuleEditing,
    /// Main, a Pending entry given the Regex strategy: the target select.
    MainRegexTarget,
    SettingsDialog,
    HelpOverlay,
    UnsavedChangesDialog,
}

impl Scene {
    pub(super) const ALL: [Scene; 14] = [
        Scene::OpeningEmpty,
        Scene::OpeningRecentLongPath,
        Scene::OpeningFoldersChosen,
        Scene::MainTwoErrors,
        Scene::MainLegendOpen,
        Scene::MainDashboard,
        Scene::MainPendingSelected,
        Scene::MainLineMatchSelected,
        Scene::MainTemplateOpen,
        Scene::MainLineRuleEditing,
        Scene::MainRegexTarget,
        Scene::SettingsDialog,
        Scene::HelpOverlay,
        Scene::UnsavedChangesDialog,
    ];

    pub(super) fn name(self) -> &'static str {
        match self {
            Scene::OpeningEmpty => "opening-empty",
            Scene::OpeningRecentLongPath => "opening-recent-long-path",
            Scene::OpeningFoldersChosen => "opening-folders-chosen",
            Scene::MainTwoErrors => "main-two-errors",
            Scene::MainLegendOpen => "main-legend-open",
            Scene::MainDashboard => "main-dashboard",
            Scene::MainPendingSelected => "main-pending-selected",
            Scene::MainLineMatchSelected => "main-linematch-selected",
            Scene::MainTemplateOpen => "main-template-open",
            Scene::MainLineRuleEditing => "main-line-rule-editing",
            Scene::MainRegexTarget => "main-regex-target",
            Scene::SettingsDialog => "settings-dialog",
            Scene::HelpOverlay => "help-overlay",
            Scene::UnsavedChangesDialog => "unsaved-changes-dialog",
        }
    }

    /// Build the `App` for this screen in `lang` and `theme`.
    ///
    /// Sets the process-wide locale as a side effect (`rust_i18n` has no
    /// per-call locale for `t!`), which is why the matrix runs in one test
    /// function and never in parallel.
    pub(super) fn build(self, lang: Lang, theme: AppTheme) -> App {
        let prefs = UserPrefs {
            theme,
            language: lang.code().into(),
            global_ignored_dirs: vec![
                ".git".into(),
                "node_modules".into(),
                "a-very-long-directory-name-that-someone-might-really-type".into(),
            ],
        };
        let profiles = match self {
            Scene::OpeningRecentLongPath => ProfileStore {
                profiles: vec![long_path_profile()],
            },
            _ => ProfileStore::default(),
        };
        rust_i18n::set_locale(lang.code());
        let mut app = App::with_state(prefs, profiles);
        app.locale = lang.code().into();

        match self {
            Scene::OpeningEmpty | Scene::OpeningRecentLongPath => {}
            Scene::OpeningFoldersChosen => {
                // Long enough to take the whole row (finding H was seen with
                // paths like these), as `long_path_profile` is for finding A.
                let long = format!(
                    "/home/reviewer/{}",
                    "very-long-project-folder-name/".repeat(4)
                );
                app.before_path = format!("{long}before");
                app.after_path = format!("{long}after");
            }
            Scene::MainTwoErrors => {
                load_main(&mut app);
                super::toast::stand_two_errors(&mut app);
            }
            Scene::MainDashboard
            | Scene::HelpOverlay
            | Scene::UnsavedChangesDialog
            | Scene::SettingsDialog => {
                load_main(&mut app);
            }
            Scene::MainLegendOpen => {
                load_main(&mut app);
                let idx = pending_index(&app);
                let _ = app.update(Message::SelectEntry(idx));
                let _ = app.update(Message::ToggleStatusLegend);
                assert!(app.status_legend_open);
            }
            Scene::MainPendingSelected => {
                load_main(&mut app);
                let idx = pending_index(&app);
                let _ = app.update(Message::SelectEntry(idx));
            }
            Scene::MainLineMatchSelected => {
                load_main(&mut app);
                let idx = linematch_index(&app);
                let _ = app.update(Message::SelectEntry(idx));
            }
            // RFC 106 Unit C, C4: the three inspector selects Unit B's scenes
            // never drew (review request 099, finding 8), so that all four are
            // measured and Tab-visited.
            Scene::MainTemplateOpen => {
                load_main(&mut app);
                let idx = pending_index(&app);
                let _ = app.update(Message::SelectEntry(idx));
                app.advanced_inspector_expanded = true;
            }
            Scene::MainLineRuleEditing => {
                load_main(&mut app);
                let idx = linematch_index(&app);
                let _ = app.update(Message::SelectEntry(idx));
                let _ = app.update(Message::EditRule(0));
            }
            Scene::MainRegexTarget => {
                load_main(&mut app);
                let idx = pending_index(&app);
                let _ = app.update(Message::SelectEntry(idx));
                let _ = app.update(Message::StrategySelected(StrategyKind::Regex));
            }
        }

        match self {
            Scene::SettingsDialog => {
                let _ = app.update(Message::OpenSettings);
            }
            Scene::HelpOverlay => app.help_open = true,
            Scene::UnsavedChangesDialog => {
                app.dirty = true;
                app.nav_guard_open = true;
                // The longest variant: the discard choice revealed.
                app.nav_guard_show_discard = true;
            }
            _ => {}
        }
        debug_assert!(matches!(
            (self, app.screen),
            (
                Scene::OpeningEmpty | Scene::OpeningRecentLongPath | Scene::OpeningFoldersChosen,
                Screen::Opening
            ) | (_, Screen::Main)
        ));
        app
    }
}

// ── Fixtures ─────────────────────────────────────────────────────────────

/// The long path that found RFC 115 finding A. Long enough to wrap in a
/// 604 px column, and to push the recent-project buttons to zero width.
fn long_path_profile() -> AuditProfile {
    let long = format!(
        "/home/reviewer/{}",
        "very-long-project-folder-name/".repeat(8)
    );
    AuditProfile {
        name: "Demo review".into(),
        before: format!("{long}before"),
        after: format!("{long}after"),
        definition: Some(format!("{long}audit.yaml")),
        ignore_file: None,
        last_used_at: None,
    }
}

fn diff(path: &str, kind: DiffType, before: Option<&str>, after: Option<&str>) -> DiffEntry {
    let stats = (kind == DiffType::Modified).then_some(DiffStats {
        lines_added: 2,
        lines_removed: 1,
        lines_unchanged: 7,
    });
    DiffEntry {
        path: path.into(),
        diff_type: kind,
        is_dir: false,
        before_text: before.map(Into::into),
        after_text: after.map(Into::into),
        is_binary: false,
        before_size: before.map(|t| t.len() as u64),
        after_size: after.map(|t| t.len() as u64),
        before_sha256: None,
        after_sha256: None,
        stats,
        error_detail: None,
    }
}

fn fixture_diffs() -> Vec<DiffEntry> {
    vec![
        diff(
            "config/server.toml",
            DiffType::Modified,
            Some("port = 80\nhost = \"a\"\n"),
            Some("port = 8080\nhost = \"a\"\ntls = true\n"),
        ),
        diff("docs/README.md", DiffType::Added, None, Some("# Title\n")),
        diff(
            "assets/legacy/a-rather-long-file-name-for-the-tree-pane-to-cope-with.txt",
            DiffType::Removed,
            Some("old\n"),
            None,
        ),
        diff(
            "src/main.rs",
            DiffType::Modified,
            Some("fn main() {}\n"),
            Some("fn main() { run(); }\n"),
        ),
        diff(
            "日本語のフォルダ/設定.yaml",
            DiffType::Added,
            None,
            Some("a: 1\n"),
        ),
    ]
}

/// Index of the first entry the engine leaves Pending (RFC 052's auto-select).
fn pending_index(app: &App) -> usize {
    app.audit_result
        .as_ref()
        .and_then(|r| {
            r.results
                .iter()
                .position(|f| f.status == AuditStatus::Pending)
        })
        .expect("the fixture leaves some entry Pending")
}

/// Index of the entry the fixture definition approves with a `LineMatch`.
fn linematch_index(app: &App) -> usize {
    app.audit_result
        .as_ref()
        .and_then(|r| {
            r.results.iter().position(|f| {
                f.entry
                    .as_ref()
                    .is_some_and(|e| matches!(e.strategy, AuditStrategy::LineMatch { .. }))
            })
        })
        .expect("the fixture has a LineMatch entry")
}

fn fixture_definition() -> AuditDefinition {
    let mut def = AuditDefinition::new_empty();
    def.entries.push(AuditEntry {
        path: "config/server.toml".into(),
        diff_type: DiffType::Modified,
        reason: "Port moved to 8080 and TLS enabled, per the change request.".into(),
        strategy: AuditStrategy::LineMatch {
            rules: vec![
                LineRule {
                    action: LineAction::Removed,
                    line: "port = 80".into(),
                },
                LineRule {
                    action: LineAction::Added,
                    line: "port = 8080".into(),
                },
            ],
        },
        enabled: true,
        ticket: Some("OPS-1234".into()),
        approved_by: Some("reviewer".into()),
        approved_at: None,
        expires_at: None,
        note: None,
        created_at: None,
        updated_at: None,
    });
    def
}

fn load_main(app: &mut App) {
    let _ = app.update(Message::DiffReady(
        fixture_diffs(),
        fixture_definition(),
        IgnoreRules::default(),
    ));
}

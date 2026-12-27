//! Top-level application state and message dispatcher (Phase 2).
//!
//! Changes from Phase 1:
//! * Toast subscription properly wired (`App::subscription`).
//! * `FilterMode` for file-tree filtering.
//! * `locale` field + `SwitchLocale` message.

use std::path::PathBuf;

use iced::widget::pane_grid;
use iced::{Element, Subscription, Task};
use snora::{AppLayout, Dialog, Toast, ToastIntent, ToastPosition};

use aaai::{
    AuditDefinition, AuditEngine, AuditResult, AuditStatus, DiffEngine, DiffType, IgnoreRules,
    config::{
        definition::{AuditEntry, AuditStrategy, LineAction, LineRule, RegexTarget},
        io as config_io,
    },
    history::{record::HistoryRecord, store as history_store},
    profile::prefs::{Theme as AppTheme, UserPrefs},
    profile::store::{AuditProfile, ProfileStore},
};
use regex::Regex as RegexCheck;

use crate::style::panel_style;
use crate::util::StrategyKind;
use crate::views::{main_view, opening};
use rust_i18n::t;

mod state;
pub use state::{
    DiffViewMode, FieldError, FilterMode, FocusTarget, InspectorState, InspectorValidation,
    OpeningValidation, PaneKind, Screen, SelectId,
};

// ── App state ─────────────────────────────────────────────────────────────

pub struct App {
    pub screen: Screen,

    // Phase 8: async diff state
    pub is_loading: bool,
    pub load_progress: Option<String>,

    // 最後に使用した IgnoreRules（rerun 時に再利用）
    pub active_ignore: IgnoreRules,

    // Opening
    /// RFC 015: optional settings (audit.yaml / .aaaiignore) section expansion
    pub optional_settings_expanded: bool,
    /// RFC 023: true while a drag is active over the window — flips
    /// `opening` into "drop here" hint mode.
    pub file_hovering: bool,
    pub before_path: String,
    pub after_path: String,
    pub definition_path: String,
    pub open_error: Option<crate::error::UserError>,
    pub opening_validation: OpeningValidation,

    // Main
    pub diffs: Vec<aaai::DiffEntry>,
    pub audit_result: Option<AuditResult>,
    pub definition: Option<AuditDefinition>,
    pub selected_index: Option<usize>,
    pub filter_mode: FilterMode,

    // Inspector
    pub inspector: InspectorState,

    // Unsaved
    pub dirty: bool,

    // RFC 021 — screen navigation continuity
    /// True when the in-memory definition has changed since the last
    /// successful audit run, so the displayed `audit_result` may be
    /// stale. Set by handlers that mutate `self.definition` (approve,
    /// undo, inspector edits); cleared by `rerun_audit`.
    pub audit_dirty: bool,
    /// Wall-clock time of the last successful definition save. `None`
    /// until the first save. Used for the toolbar "Saved Nm ago" mark.
    pub last_saved_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Wall-clock time of the last successful report export. `None`
    /// until the first export. Used for the toolbar "Reported Nm ago" mark.
    pub last_reported_at: Option<chrono::DateTime<chrono::Utc>>,

    // Toasts
    pub toasts: Vec<Toast<Message>>,
    pub toast_id: u64,
    /// Errors that stand until dismissed, newest first (RFC 115 §S2b D).
    pub errors: Vec<toast::StandingError>,
    pub error_id: u64,

    // Locale
    pub locale: String,

    // Phase 10: theme
    pub theme: AppTheme,
    /// RFC 116 §S2 — the desktop's light/dark mode as last reported. Only
    /// `design_tokens::resolve` reads it, and only when `theme` is `System`.
    pub os_mode: iced::theme::Mode,
    /// RFC 092 — resolved design tokens for the active theme.
    /// Updated on SetTheme; read by every view for token-driven styling.
    pub design_tokens: snora::design::Tokens,

    // RFC 011: diff view tab selection
    pub diff_view_mode: DiffViewMode,

    // RFC 005: keyboard focus
    pub focus_target: FocusTarget,
    pub prefs: UserPrefs,

    // RFC 036: Settings dialog
    pub settings_open: bool,
    pub settings_draft: UserPrefs,

    // RFC 038: keyboard help overlay
    pub help_open: bool,

    // RFC 041: navigation guard (unsaved-changes confirmation)
    pub nav_guard_open: bool,
    /// RFC 086 — whether the secondary "Discard and leave" action is revealed.
    /// Hidden by default so the safest choice (Stay / Save) is easiest; the
    /// user must click "More choices" to expose the data-losing option.
    pub nav_guard_show_discard: bool,

    /// RFC 046 — set when a save-as dialog is opened from NavGuardSaveAndLeave.
    /// Tells `DefinitionSavePathPicked` to call `do_leave_to_opening()` after saving.
    pub pending_leave_to_opening: bool,

    /// RFC 048 — progressive disclosure in the Inspector.
    /// `false` = show Reason + Strategy only (default for new users).
    /// `true`  = show all fields (expert mode, global across entries).
    pub advanced_inspector_expanded: bool,

    /// RFC 069 — scroll-sync guard for side-by-side diff panes.
    /// Prevents the programmatic scroll that syncs the peer pane from
    /// bouncing back through on_scroll and creating an infinite loop.
    pub diff_scroll_syncing: bool,

    /// RFC 077 — first-audit coach line: hidden once the user dismisses it.
    pub coach_dismissed: bool,

    /// RFC 076 — status legend popover is open.
    pub status_legend_open: bool,

    // Phase 10: resizable pane layout
    pub panes: pane_grid::State<PaneKind>,
    pub focus: Option<pane_grid::Pane>,

    // Phase 3: profiles
    pub profiles: ProfileStore,
    pub profile_name_input: String,

    // Phase 3: ignore rules (loaded at audit start)
    pub ignore_path: String,

    // Phase 5: file tree search
    pub search_query: String,

    // Phase 10: directory collapse state
    pub collapsed_dirs: std::collections::HashSet<String>,

    // Phase 6: undo stack (stores path of last upserted entry)
    pub undo_stack: Vec<String>,

    /// RFC 106 Unit B, B2 — the dropdown that is open, if any. A select is
    /// open when the application says so.
    pub open_select: Option<SelectId>,
    /// The window's size, kept from the runtime's resize events, for the one
    /// view that has to know it: the Settings dialog's scroll budget (RFC 110).
    pub window_size: iced::Size,

    /// RFC 106 Unit B, B0b — every settings write a test caused, in order. See
    /// [`App::persist_prefs`].
    #[cfg(test)]
    pub(crate) recorded_saves: Vec<SavedFile>,
}

/// Which of the operator's two settings files a write was meant for.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SavedFile {
    Prefs,
    Profiles,
}

impl Default for App {
    /// The running application: user state is read from disk, once.
    fn default() -> Self {
        let (prefs, profiles) = load_user_state();
        Self::with_state(prefs, profiles)
    }
}

/// The only place the GUI reads the operator's `prefs.yaml` and
/// `profiles.yaml` to build an [`App`].
#[cfg(not(test))]
fn load_user_state() -> (UserPrefs, ProfileStore) {
    (UserPrefs::load(), ProfileStore::load().unwrap_or_default())
}

/// RFC 106 Unit A / RFC 104 §7a gate S1 — a test must never read the
/// operator's real settings. Under `cfg(test)` the disk read is a tripwire, so
/// a test that reaches it through `App::default()` or `..Default::default()`
/// fails loudly instead of silently depending on whoever runs it. Build the
/// state explicitly with [`App::for_test`] or [`App::with_state`].
#[cfg(test)]
fn load_user_state() -> (UserPrefs, ProfileStore) {
    panic!(
        "a test built an App from the operator's saved settings; \
         use App::for_test() or App::with_state(prefs, profiles)"
    )
}

impl App {
    /// An `App` with factory-default settings and no saved profiles, for
    /// tests. Reads no file (see [`load_user_state`]).
    #[cfg(test)]
    pub(crate) fn for_test() -> Self {
        Self::with_state(UserPrefs::default(), ProfileStore::default())
    }

    /// Build an `App` from the state it starts with, touching no file.
    ///
    /// `Default` is this plus the two disk reads, so the running application
    /// is unchanged. A non-empty `prefs.language` is applied to the process
    /// locale, as before.
    pub(crate) fn with_state(prefs: UserPrefs, profiles: ProfileStore) -> Self {
        // RFC 106 Unit B, B0c — any test that builds an `App` has declared the
        // process a test: from here, resolving the operator's real state
        // directory panics, whatever route reaches it. Production is untouched.
        #[cfg(test)]
        aaai::refuse_os_state_for_this_process();
        // RFC 036 — apply the stored language immediately.
        if !prefs.language.is_empty() {
            rust_i18n::set_locale(&prefs.language);
        }
        App {
            screen: Screen::Opening,
            optional_settings_expanded: false,
            file_hovering: false,
            is_loading: false,
            load_progress: None,
            active_ignore: IgnoreRules::default(),
            before_path: String::new(),
            after_path: String::new(),
            definition_path: String::new(),
            open_error: None,
            opening_validation: OpeningValidation::default(),
            diffs: Vec::new(),
            audit_result: None,
            definition: None,
            selected_index: None,
            filter_mode: FilterMode::ChangedOnly,
            inspector: InspectorState::default(),
            dirty: false,
            audit_dirty: false,
            last_saved_at: None,
            last_reported_at: None,
            toasts: Vec::new(),
            toast_id: 0,
            errors: Vec::new(),
            error_id: 0,
            locale: rust_i18n::locale().to_string(),
            theme: prefs.theme,
            os_mode: iced::theme::Mode::None,
            design_tokens: crate::design_tokens::tokens_for(&prefs.theme, iced::theme::Mode::None),
            prefs,
            settings_open: false,
            settings_draft: UserPrefs::default(),
            help_open: false,
            nav_guard_open: false,
            nav_guard_show_discard: false,
            pending_leave_to_opening: false,
            advanced_inspector_expanded: false,
            diff_scroll_syncing: false,
            coach_dismissed: false,
            status_legend_open: false,
            diff_view_mode: DiffViewMode::default(),
            focus_target: FocusTarget::default(),
            profiles,
            profile_name_input: String::new(),
            ignore_path: String::new(),
            search_query: String::new(),
            collapsed_dirs: std::collections::HashSet::new(),
            undo_stack: Vec::new(),
            open_select: None,
            window_size: iced::Size::new(1280.0, 720.0),
            panes: {
                let (tree, _) = pane_grid::State::new(PaneKind::FileTree);
                // We'll rebuild panes in rerun_audit/DiffReady; use placeholder here.
                tree
            },
            focus: None,
            #[cfg(test)]
            recorded_saves: Vec::new(),
        }
    }

    /// Write `prefs.yaml`. **The only place the GUI does.**
    ///
    /// RFC 104 §7a gate S1, write half: a test must never write the
    /// operator's real settings. Under `cfg(test)` the write is recorded in
    /// [`App::recorded_saves`] instead, so a harness that presses *Save* still
    /// works and a test can assert that a save happened. The running
    /// application is unchanged.
    pub(in crate::app) fn persist_prefs(&mut self) {
        #[cfg(not(test))]
        self.prefs.save();
        #[cfg(test)]
        self.recorded_saves.push(SavedFile::Prefs);
    }

    /// Write `profiles.yaml`; see [`App::persist_prefs`]. Under `cfg(test)`
    /// it records the write and reports success.
    pub(in crate::app) fn persist_profiles(&mut self) -> anyhow::Result<()> {
        #[cfg(not(test))]
        {
            self.profiles.save()
        }
        #[cfg(test)]
        {
            self.recorded_saves.push(SavedFile::Profiles);
            Ok(())
        }
    }

    /// Stamp a profile's `last_used_at` and write `profiles.yaml`
    /// (`ProfileStore::touch` saves, and to the operator's real config
    /// directory). The third door to that file, found by the keyboard check's
    /// press of *Open* under `strace` (RFC 106 Unit B): so it, too, is
    /// recorded under `cfg(test)` and not performed. Returns whether a profile
    /// of that name exists.
    pub(in crate::app) fn touch_profile(&mut self, name: &str) -> anyhow::Result<bool> {
        #[cfg(not(test))]
        {
            self.profiles.touch(name)
        }
        #[cfg(test)]
        {
            let found = self.profiles.profiles.iter().any(|p| p.name == name);
            if found {
                self.recorded_saves.push(SavedFile::Profiles);
            }
            Ok(found)
        }
    }
}

mod message;
pub use message::Message;

pub(crate) mod panes;

pub(crate) mod subscription;
mod toast;
pub(crate) use toast::ToastKind;
mod update;
pub(crate) mod view;

#[cfg(test)]
mod tests;

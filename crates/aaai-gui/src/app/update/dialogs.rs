use super::super::view::Modal;
use super::super::*;

impl App {
    pub(in crate::app) fn set_theme(&mut self, t: AppTheme) {
        self.theme = t;
        self.refresh_design_tokens();
        self.prefs.theme = t;
        self.persist_prefs();
    }

    /// Recompute the design tokens from the current choice and OS mode.
    pub(in crate::app) fn refresh_design_tokens(&mut self) {
        self.design_tokens = crate::design_tokens::tokens_for(&self.theme, self.os_mode);
    }

    /// RFC 116 §S2 — the desktop switched (or first reported) light/dark. Only
    /// a `System` choice looks different for it; the resolver decides.
    pub(in crate::app) fn system_theme_changed(&mut self, mode: iced::theme::Mode) {
        self.os_mode = mode;
        self.refresh_design_tokens();
    }

    pub(in crate::app) fn switch_locale(&mut self, code: String) {
        rust_i18n::set_locale(&code);
        self.locale = code;
    }

    /// Close the unsaved-changes dialog and put the focus back on "← Open".
    pub(in crate::app) fn nav_guard_cancel(&mut self) -> Task<Message> {
        self.nav_guard_open = false;
        self.nav_guard_show_discard = false;
        iced::widget::operation::focus(crate::views::main_view::OPEN_BUTTON_ID)
    }

    pub(in crate::app) fn nav_guard_reveal_discard(&mut self) {
        self.nav_guard_show_discard = true;
    }

    pub(in crate::app) fn nav_guard_discard_and_leave(&mut self) {
        self.nav_guard_open = false;
        self.dirty = false;
        self.do_leave_to_opening();
    }

    pub(in crate::app) fn nav_guard_save_and_leave(&mut self) -> Task<Message> {
        // Inline save; navigate on success, show error and stay on failure.
        let path = PathBuf::from(&self.definition_path);
        if path.as_os_str().is_empty() {
            // RFC 046 — open save-as dialog; navigate after a successful pick+save.
            self.nav_guard_open = false;
            self.pending_leave_to_opening = true;
            let title = t!("dialog.save_approvals_file").to_string();
            return Task::perform(
                async move {
                    rfd::AsyncFileDialog::new()
                        .set_title(title)
                        .set_file_name("audit.yaml")
                        .add_filter("YAML", &["yaml", "yml"])
                        .save_file()
                        .await
                        .map(|h| h.path().to_path_buf())
                },
                Message::DefinitionSavePathPicked,
            );
        }
        if let Some(def) = &self.definition {
            match config_io::save(def, &path, true) {
                Ok(()) => {
                    self.dirty = false;
                    self.last_saved_at = Some(chrono::Utc::now());
                    self.nav_guard_open = false;
                    self.do_leave_to_opening();
                }
                Err(e) => {
                    let user_err = crate::error::UserError::from_i18n("error.save.failed");
                    let full_message = format!("{}\n({})", user_err.message, e);
                    self.push_error_with_hint(
                        t!("toast.save_failed").as_ref(),
                        &full_message,
                        &user_err.hint,
                    );
                    self.nav_guard_open = false;
                    // Do NOT navigate — user must resolve the save error.
                }
            }
        }
        Task::none()
    }

    pub(in crate::app) fn toggle_help(&mut self) -> Task<Message> {
        if self.help_open {
            self.close_help()
        } else {
            self.help_open = true;
            // The task runs on the new view, where Close exists (RFC 110).
            iced::widget::operation::focus(crate::views::help_overlay::FIRST_FOCUS_ID)
        }
    }

    /// Close Help and put the focus back on the footer's Help button.
    pub(in crate::app) fn close_help(&mut self) -> Task<Message> {
        self.help_open = false;
        iced::widget::operation::focus(super::super::view::HELP_BUTTON_ID)
    }

    /// Escape on the page: deselect. Escape with a dialog open never reaches
    /// here — the keyboard table is silent under a dialog and snora's own
    /// Escape publishes `CloseModals` (RFC 110 §4.1).
    pub(in crate::app) fn escape_key(&mut self) {
        self.selected_index = None;
    }

    pub(in crate::app) fn toggle_status_legend(&mut self) {
        self.status_legend_open = !self.status_legend_open;
    }

    pub(in crate::app) fn dismiss_coach(&mut self) {
        self.coach_dismissed = true;
    }

    pub(in crate::app) fn open_settings(&mut self) -> Task<Message> {
        self.settings_draft = self.prefs.clone();
        self.settings_open = true;
        // Open on the first control by name, not by the opener's position.
        iced::widget::operation::focus(crate::views::settings_dialog::FIRST_FOCUS_ID)
    }

    /// Cancel Settings: revert the live-preview theme, abandon the draft and
    /// put the focus back on the footer's Settings button.
    pub(in crate::app) fn close_settings(&mut self) -> Task<Message> {
        // RFC 093 — revert live-preview theme change on cancel.
        let original = self.prefs.theme;
        self.theme = original;
        self.refresh_design_tokens();
        self.settings_open = false;
        self.open_select = None;
        // draft is abandoned; prefs remain unchanged
        iced::widget::operation::focus(super::super::view::SETTINGS_BUTTON_ID)
    }

    pub(in crate::app) fn save_settings(&mut self) -> Task<Message> {
        self.prefs = self.settings_draft.clone();
        // Trim empty entries before saving
        self.prefs
            .global_ignored_dirs
            .retain(|d| !d.trim().is_empty());
        // Apply language change immediately
        if !self.prefs.language.is_empty() {
            rust_i18n::set_locale(&self.prefs.language);
            self.locale = self.prefs.language.clone();
        }
        // RFC 093 — commit live-preview theme; tokens already applied.
        self.theme = self.prefs.theme;
        self.refresh_design_tokens();
        self.persist_prefs();
        self.settings_open = false;
        self.open_select = None;
        iced::widget::operation::focus(super::super::view::SETTINGS_BUTTON_ID)
    }

    pub(in crate::app) fn settings_language_changed(&mut self, code: String) {
        self.settings_draft.language = code;
    }

    pub(in crate::app) fn settings_theme_changed(&mut self, theme: AppTheme) {
        self.settings_draft.theme = theme;
        self.theme = theme;
        self.refresh_design_tokens();
    }

    pub(in crate::app) fn settings_ignore_dir_add(&mut self) {
        self.settings_draft.global_ignored_dirs.push(String::new());
    }

    pub(in crate::app) fn settings_ignore_dir_edit(&mut self, i: usize, s: String) {
        if let Some(entry) = self.settings_draft.global_ignored_dirs.get_mut(i) {
            *entry = s;
        }
    }

    pub(in crate::app) fn settings_ignore_dir_remove(&mut self, i: usize) {
        let dirs = &mut self.settings_draft.global_ignored_dirs;
        if i < dirs.len() {
            dirs.remove(i);
        }
    }

    /// RFC 110 §4.1 — **the one dismissal path** for the three dialogs. snora
    /// publishes it for Escape and for a click outside the card; each dialog's
    /// own Cancel / Close button runs the same handler, so no route to
    /// "closed" skips its cleanup.
    pub(in crate::app) fn close_modals(&mut self) -> Task<Message> {
        match self.open_modal() {
            Some(Modal::Settings) => self.close_settings(),
            Some(Modal::Help) => self.close_help(),
            Some(Modal::NavGuard) => self.nav_guard_cancel(),
            None => Task::none(),
        }
    }

    pub(in crate::app) fn close_menus(&mut self) {
        // snora 0.78: a click outside an open select (or menu) is published as
        // the layout's `on_close_menus`, which we set. We have one dropdown
        // open at most, so "close whichever is open" is closing it. (Escape
        // arrives as `SelectOpenChanged(id, false)`.)
        self.open_select = None;
    }

    pub(in crate::app) fn dismiss_toast(&mut self, id: u64) {
        self.toasts.retain(|t| t.id != id);
    }

    /// Remove one standing error and no other. Where focus goes if its × had it
    /// is snora's (RFC-120), not ours.
    pub(in crate::app) fn dismiss_error(&mut self, id: u64) {
        self.errors.retain(|e| e.id != id);
    }

    pub(in crate::app) fn relative_time_tick(&mut self) {
        // No-op at the state level — receiving this message
        // causes iced to re-render, which is enough to refresh
        // the "Saved Nm ago" labels through humanize_since.
    }
}

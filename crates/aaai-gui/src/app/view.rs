use super::*;

/// The ids of the controls that open the dialogs. Closing a dialog focuses its
/// opener again (RFC 110 §4.2): a keyboard user lands where they were.
pub(crate) const HELP_BUTTON_ID: &str = "footer-help";
pub(crate) const SETTINGS_BUTTON_ID: &str = "footer-settings";

/// Where toasts stand. RFC 115 §S2b D: a position where a standing error toast
/// covers no control and no status in the fixed chrome (the toolbar and the
/// footer); `layout_check/tests/toast.rs` holds that.
/// The id of the region that holds the standing errors (RFC 115 §S2b D), so
/// the layout check can find its rectangle.
pub(crate) const ERROR_REGION_ID: &str = "error-region";

pub(crate) const TOAST_POSITION: ToastPosition = ToastPosition::BottomEnd;

/// The three dialogs, in the order `App::open_modal` tests them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Modal {
    Settings,
    Help,
    NavGuard,
}

impl App {
    pub(crate) fn view(&self) -> Element<'_, Message> {
        let screen = match self.screen {
            Screen::Opening => opening::view(self),
            Screen::Main => main_view::view(self),
        };
        // RFC 115 §S2b D: a standing error is part of the layout, above the
        // screen's own content on every screen. It moves the content down and
        // covers nothing; with no error it takes no space.
        //
        // The region's slot is **always** the body's first child, empty or not,
        // and **always the same kind of widget** (a container; empty, it holds a
        // zero-height space). iced carries a control's focus by its place in the
        // tree, and a slot that changed kind when an error appeared dropped the
        // reader's focus from any control not named with `keeps_focus`
        // (`an_error_appearing_does_not_move_focus` is red with a bare space).
        let region: Element<'_, Message> = self.error_region().unwrap_or_else(|| {
            iced::widget::container(iced::widget::space().height(0))
                .id(iced::widget::Id::new(ERROR_REGION_ID))
                .into()
        });
        let body: Element<'_, Message> = iced::widget::column![region, screen].into();

        let footer = self.view_footer();

        let mut layout = AppLayout::new(body)
            .footer(footer)
            .toasts(self.toasts.clone())
            .toast_position(TOAST_POSITION)
            .direction(crate::i18n::layout_direction())
            .on_close_modals(Message::CloseModals)
            .on_close_menus(Message::CloseMenus);

        // RFC 110 §4 — the dialog is a layer of snora's layout, not a `stack!`
        // of ours: snora paints the preset-aware dim and the token-styled
        // card, contains the pointer, takes the page out of Tab order and
        // answers Escape and an outside click with `CloseModals`.
        if let Some(content) = self.modal_content() {
            layout = layout.dialog(Dialog::new(content));
        }

        // RFC 110 §0.1 — the design path: token-styled dim, dialog card and
        // toasts. The unstyled `snora::render` paints no card at all.
        snora::design::render(layout, &self.design_tokens)
    }

    /// The standing errors as snora notices, newest first, each dismissed on
    /// its own; `None` when nothing stands.
    fn error_region(&self) -> Option<Element<'_, Message>> {
        if self.errors.is_empty() {
            return None;
        }
        let t = &self.design_tokens;
        let mut col = iced::widget::column![].spacing(t.spacing.sm);
        for e in &self.errors {
            col = col.push(
                snora::design::notice::Notice::new(
                    t,
                    snora::design::Tone::Danger,
                    e.body.clone(),
                    crate::i18n::layout_direction(),
                )
                .title(e.title.clone())
                .dismiss(Message::DismissError(e.id))
                .render(),
            );
        }
        // Bounded (RFC 115 §S2b E): at most what is left once the panes keep
        // their minimum height; beyond that the errors scroll inside the
        // region. snora brings the focused `×` into view.
        Some(
            iced::widget::container(iced::widget::scrollable(col))
                .id(iced::widget::Id::new(ERROR_REGION_ID))
                .padding(t.spacing.md)
                .width(iced::Length::Fill)
                .max_height(crate::app::panes::error_region_max_h(
                    self.window_size.height,
                ))
                .into(),
        )
    }

    /// Which dialog is open, if any. **The one place that decides precedence**
    /// (RFC 110 §4.1): Settings, then Help, then the navigation guard, the last
    /// two only on Main, where they can be opened. The layout holds one dialog
    /// slot, and the three are mutually exclusive by construction.
    pub(super) fn open_modal(&self) -> Option<Modal> {
        if self.settings_open {
            Some(Modal::Settings)
        } else if matches!(self.screen, Screen::Main) && self.help_open {
            Some(Modal::Help)
        } else if matches!(self.screen, Screen::Main) && self.nav_guard_open {
            Some(Modal::NavGuard)
        } else {
            None
        }
    }

    /// The content of the open dialog, for `AppLayout::dialog`.
    fn modal_content(&self) -> Option<Element<'_, Message>> {
        Some(match self.open_modal()? {
            Modal::Settings => crate::views::settings_dialog::view(
                &self.settings_draft,
                &self.locale,
                &self.design_tokens,
                self.open_select,
                self.window_size,
            ),
            Modal::Help => crate::views::help_overlay::view(&self.design_tokens),
            Modal::NavGuard => {
                crate::views::nav_guard::view(self.nav_guard_show_discard, &self.design_tokens)
            }
        })
    }

    /// Is any dialog open? The question the page's keyboard shortcuts ask; the
    /// answer is `open_modal`'s, so the two cannot disagree.
    pub(crate) fn any_modal_open(&self) -> bool {
        self.open_modal().is_some()
    }

    /// What the keyboard subscription makes of one keyboard event, **now**: the
    /// table `subscription` listens with. Exists so a test asks the same
    /// question the subscription answers.
    #[cfg(test)]
    pub(crate) fn subscription_key_event(&self, event: iced::keyboard::Event) -> Message {
        if self.any_modal_open() {
            subscription::modal_key_event(event)
        } else {
            subscription::page_key_event(event)
        }
    }

    pub(in crate::app) fn view_footer(&self) -> Element<'_, Message> {
        use iced::widget::tooltip::Position;
        use iced::{
            Alignment::Center,
            Length,
            widget::{container, row, space, text, tooltip},
        };

        // RFC 036 — language picker moved to Settings dialog.
        // RFC 038 — Help overlay + settings dialog buttons.
        //
        // RFC 115 §S1 — these are the only route to the theme picker (and so
        // to the high-contrast themes), so each carries a visible text label
        // beside its glyph, a resting border (`btn_secondary`) and 44 px of
        // padding-derived height. The tooltips stay as supplementary help.
        let footer_btn = |id: &'static str,
                          glyph: &'static str,
                          label: String,
                          tooltip_text: String,
                          msg: Message|
         -> Element<'_, Message> {
            let tokens = &self.design_tokens;
            tooltip(
                snora::design::control(
                    tokens,
                    row![
                        text(glyph)
                            .size(tokens.typography.label.size)
                            .line_height(tokens.typography.label.line_height),
                        text(label)
                            .size(tokens.typography.label.size)
                            .line_height(tokens.typography.label.line_height),
                    ]
                    .spacing(tokens.spacing.xs)
                    .align_y(Center),
                    crate::i18n::layout_direction(),
                )
                .on_press(msg)
                .id(id)
                .padding(iced::Padding::from([tokens.spacing.lg, tokens.spacing.lg]))
                .style({
                    let t = tokens.clone();
                    move |_th, s| crate::style::btn_secondary(&t, s)
                }),
                text(tooltip_text)
                    .size(tokens.typography.body_small.size)
                    .line_height(tokens.typography.body_small.line_height),
                Position::Top,
            )
            .into()
        };

        let help_btn = footer_btn(
            HELP_BUTTON_ID,
            "?",
            t!("help.button_label").to_string(),
            t!("help.title").to_string(),
            Message::ToggleHelp,
        );

        let settings_btn = footer_btn(
            SETTINGS_BUTTON_ID,
            "⚙",
            t!("settings.button_tooltip").to_string(),
            t!("settings.button_tooltip").to_string(),
            Message::OpenSettings,
        );

        let left: Element<'_, Message> = if self.dirty {
            text(t!("footer.unsaved"))
                .size(self.design_tokens.typography.body_small.size)
                .line_height(self.design_tokens.typography.body_small.line_height)
                .color(crate::style::to_iced(self.design_tokens.palette.warning))
                .into()
        } else {
            text("")
                .size(self.design_tokens.typography.body_small.size)
                .line_height(self.design_tokens.typography.body_small.line_height)
                .into()
        };

        container(
            row![
                left,
                space().width(Length::Fill),
                help_btn,
                settings_btn,
                text(format!("v{}", env!("CARGO_PKG_VERSION")))
                    .size(self.design_tokens.typography.body_small.size)
                    .line_height(self.design_tokens.typography.body_small.line_height),
            ]
            .align_y(Center)
            .spacing(self.design_tokens.spacing.md),
        )
        .width(Length::Fill)
        .padding(iced::Padding::from([
            self.design_tokens.spacing.xs,
            self.design_tokens.spacing.lg,
        ]))
        .style(panel_style(self.design_tokens.clone()))
        .into()
    }
}

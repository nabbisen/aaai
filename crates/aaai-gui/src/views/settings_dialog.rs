//! Settings dialog view (RFC 036).
//!
//! Builds the dialog's content. The dialog goes to snora as `AppLayout::dialog`
//! (`App::view`, RFC 110): snora paints the dim, the card and the centring.

use iced::{
    Element, Length, Padding,
    widget::{column, container, row, scrollable, space, text, text_input},
};
use rust_i18n::t;

use crate::app::{Message, SelectId};
use aaai::profile::prefs::UserPrefs;

/// The id of the dialog's first control, the theme drop-down. `App` focuses it
/// when the dialog opens, so the landing spot is named and not whatever sat at
/// the opener's position (RFC 110, review 106 item 5).
pub const FIRST_FOCUS_ID: &str = "settings-theme";

/// Build the settings dialog box (without the backdrop overlay).
///
/// `draft` is the mutable copy being edited; `locale` is the *currently active*
/// locale code so the language picker can show the right selection.
pub fn view<'a>(
    draft: &'a UserPrefs,
    locale: &'a str,
    tokens: &'a snora::design::Tokens,
    open_select: Option<SelectId>,
    window: iced::Size,
) -> Element<'a, Message> {
    // The dialog is as tall as its content, up to the window: past that the
    // sections scroll and the title and the Save / Cancel row stay put. Every
    // control is at least `targets.min` (44 px) high, so the content is tall,
    // and at 800 x 550 a fixed column starved the last row — Save and Cancel —
    // of any room at all (RFC 106 Unit B, B1).
    //
    // The window's size is the application's (`App::window_size`), not a
    // `responsive`'s: snora's card shrinks to its content, and a `responsive`
    // is as large as the room it is given, so inside the card it would fill
    // the window (RFC 110).
    dialog(
        draft,
        locale,
        tokens,
        open_select,
        scroll_budget(window, tokens),
    )
}

/// Room for the scrolling part of the dialog in a window of `window` size:
/// what is left after the dialog's own padding, the pinned title, the pinned
/// action row (at least the minimum target), the two rules and the gaps
/// between its five rows, and a margin to the window's edge.
fn scroll_budget(window: iced::Size, tokens: &snora::design::Tokens) -> f32 {
    let title = tokens.typography.title.size * tokens.typography.title.line_height;
    let actions = tokens.targets.min;
    let rules = 2.0;
    let gaps = 4.0 * tokens.spacing.lg;
    // snora's card pads its content by `spacing.lg` on every side.
    let padding = 2.0 * tokens.spacing.lg;
    let margin = 2.0 * tokens.spacing.lg;
    (window.height - padding - title - actions - rules - gaps - margin)
        .max(2.0 * tokens.targets.min)
}

fn dialog<'a>(
    draft: &'a UserPrefs,
    locale: &'a str,
    tokens: &'a snora::design::Tokens,
    open_select: Option<SelectId>,
    scroll_max: f32,
) -> Element<'a, Message> {
    // ── Title ─────────────────────────────────────────────────────────
    let title = text(t!("settings.title").to_string())
        .size(tokens.typography.title.size)
        .line_height(tokens.typography.title.line_height)
        .font(iced::Font {
            weight: iced::font::Weight::Bold,
            ..Default::default()
        });

    // ── Language section ──────────────────────────────────────────────
    let lang_label = text(t!("settings.language").to_string())
        .size(tokens.typography.label.size)
        .line_height(tokens.typography.label.line_height);

    // Use the existing SUPPORTED_LOCALES from i18n module.
    // Language picker: labels are the own-language names ("English", "日本語").
    let labels: Vec<&'static str> = crate::i18n::SUPPORTED_LOCALES
        .iter()
        .map(|(_, label)| *label)
        .collect();

    // Active selection: prefer the draft language if set, else the live locale.
    let active_code = if !draft.language.is_empty() {
        &draft.language
    } else {
        locale
    };
    let active_label: &'static str = crate::i18n::SUPPORTED_LOCALES
        .iter()
        .find(|(c, _)| *c == active_code)
        .map(|(_, l)| *l)
        .unwrap_or("English");

    let lang_pick = snora::design::select(
        tokens,
        labels,
        Some(&active_label),
        |label: &'static str| {
            let code = crate::i18n::SUPPORTED_LOCALES
                .iter()
                .find(|(_, l)| *l == label)
                .map(|(c, _)| c.to_string())
                .unwrap_or_default();
            Message::SettingsLanguageChanged(code)
        },
        crate::i18n::layout_direction(),
    )
    .opened(open_select == Some(SelectId::SettingsLanguage))
    .on_open_change(|open| Message::SelectOpenChanged(SelectId::SettingsLanguage, open));

    let language_section = column![lang_label, lang_pick,].spacing(tokens.spacing.sm);

    // ── Ignored directories section ───────────────────────────────────
    let ignored_label = text(t!("settings.ignored_dirs").to_string())
        .size(tokens.typography.label.size)
        .line_height(tokens.typography.label.line_height)
        .font(iced::Font {
            weight: iced::font::Weight::Semibold,
            ..Default::default()
        });

    let ignored_hint = text(t!("settings.ignored_dirs_hint").to_string())
        .size(tokens.typography.body_small.size)
        .line_height(tokens.typography.body_small.line_height)
        .color(crate::style::to_iced(tokens.palette.text_muted));

    let placeholder = t!("settings.dir_placeholder").to_string();

    let dir_rows: Vec<Element<'_, Message>> = draft
        .global_ignored_dirs
        .iter()
        .enumerate()
        .map(|(i, dir)| {
            let input = text_input(&placeholder, dir)
                .on_input(move |s| Message::SettingsIgnoreDirEdit(i, s))
                .padding(Padding::from([tokens.spacing.xs, tokens.spacing.sm]))
                .size(tokens.typography.body_small.size)
                .line_height(tokens.typography.body_small.line_height)
                .width(Length::Fill);

            let remove_btn = snora::design::control(
                tokens,
                text("×")
                    .size(tokens.typography.label.size)
                    .line_height(tokens.typography.label.line_height)
                    .color(crate::style::to_iced(tokens.palette.text_muted)),
                crate::i18n::layout_direction(),
            )
            .on_press(Message::SettingsIgnoreDirRemove(i))
            .padding(Padding::from([tokens.spacing.xs, tokens.spacing.sm]))
            .style({
                let t = tokens.clone();
                move |_th, s| crate::style::btn_ghost(&t, s)
            });

            row![input, remove_btn]
                .spacing(tokens.spacing.xs)
                .align_y(iced::Alignment::Center)
                .into()
        })
        .collect();

    let add_btn = snora::design::control(
        tokens,
        text(t!("settings.add_dir").to_string())
            .size(tokens.typography.label.size)
            .line_height(tokens.typography.label.line_height),
        crate::i18n::layout_direction(),
    )
    .on_press(Message::SettingsIgnoreDirAdd)
    // It adds a row *before* itself, and a keyboard press must leave focus
    // here: inside snora's `render` a control that is pressed and whose
    // surroundings change loses focus unless it says it keeps it (RFC-137).
    .keeps_focus("settings-add-dir")
    .padding(Padding::from([tokens.spacing.xs, tokens.spacing.sm]))
    .style({
        let t = tokens.clone();
        move |_th, s| crate::style::btn_ghost(&t, s)
    });

    let dir_list = scrollable(column(dir_rows).spacing(tokens.spacing.xs)).height(Length::Shrink);

    let ignored_section =
        column![ignored_label, ignored_hint, dir_list, add_btn,].spacing(tokens.spacing.sm);

    // ── Action buttons ────────────────────────────────────────────────
    let cancel_btn = snora::design::control(
        tokens,
        text(t!("settings.cancel").to_string())
            .size(tokens.typography.label.size)
            .line_height(tokens.typography.label.line_height),
        crate::i18n::layout_direction(),
    )
    .on_press(Message::CloseSettings)
    .padding(Padding::from([tokens.spacing.sm, tokens.spacing.lg]))
    .style({
        let t = tokens.clone();
        move |_th, s| crate::style::btn_secondary(&t, s)
    });

    let save_btn = snora::design::control(
        tokens,
        text(t!("settings.save").to_string())
            .size(tokens.typography.label.size)
            .line_height(tokens.typography.label.line_height),
        crate::i18n::layout_direction(),
    )
    .on_press(Message::SaveSettings)
    .padding(Padding::from([tokens.spacing.sm, tokens.spacing.lg]));

    let actions = row![space().width(Length::Fill), cancel_btn, save_btn,]
        .spacing(tokens.spacing.sm)
        .align_y(iced::Alignment::Center);

    // ── Dialog box ────────────────────────────────────────────────────
    // ── Theme picker (RFC 093) ─────────────────────────────────────────────
    let theme_label = text(t!("settings.theme").to_string())
        .size(tokens.typography.label.size)
        .line_height(tokens.typography.label.line_height)
        .font(iced::Font {
            weight: iced::font::Weight::Semibold,
            ..Default::default()
        });

    let theme_options: Vec<aaai::profile::prefs::Theme> =
        aaai::profile::prefs::Theme::choices().to_owned();

    let theme_labels: Vec<String> = theme_options
        .iter()
        .map(|th| {
            let key = match th {
                aaai::profile::prefs::Theme::Light => "settings.theme_light",
                aaai::profile::prefs::Theme::Dark => "settings.theme_dark",
                aaai::profile::prefs::Theme::System => "settings.theme_system",
                aaai::profile::prefs::Theme::HighContrastLight => {
                    "settings.theme_high_contrast_light"
                }
                aaai::profile::prefs::Theme::HighContrastDark => {
                    "settings.theme_high_contrast_dark"
                }
            };
            t!(key).to_string()
        })
        .collect();

    let active_theme_label = {
        let key = match draft.theme {
            aaai::profile::prefs::Theme::Light => "settings.theme_light",
            aaai::profile::prefs::Theme::Dark => "settings.theme_dark",
            aaai::profile::prefs::Theme::System => "settings.theme_system",
            aaai::profile::prefs::Theme::HighContrastLight => "settings.theme_high_contrast_light",
            aaai::profile::prefs::Theme::HighContrastDark => "settings.theme_high_contrast_dark",
        };
        t!(key).to_string()
    };

    let theme_pick = snora::design::select(
        tokens,
        theme_labels.clone(),
        Some(&active_theme_label),
        move |selected: String| {
            // Map selected label back to Theme variant
            let matched = theme_options
                .iter()
                .zip(theme_labels.iter())
                .find(|(_, lbl)| **lbl == selected)
                .map(|(th, _)| *th)
                .unwrap_or(aaai::profile::prefs::Theme::Light);
            Message::SettingsThemeChanged(matched)
        },
        crate::i18n::layout_direction(),
    )
    .id(iced::widget::Id::new(FIRST_FOCUS_ID))
    .opened(open_select == Some(SelectId::SettingsTheme))
    .on_open_change(|open| Message::SelectOpenChanged(SelectId::SettingsTheme, open));

    let theme_section = column![theme_label, theme_pick].spacing(tokens.spacing.sm);

    let sections = column![
        theme_section,
        separator(tokens),
        language_section,
        separator(tokens),
        ignored_section,
    ]
    .spacing(tokens.spacing.lg)
    // Room for the scrollbar beside the content.
    .padding(Padding::ZERO.right(tokens.spacing.md));

    let body = column![
        title,
        separator(tokens),
        container(scrollable(sections)).max_height(scroll_max),
        separator(tokens),
        actions,
    ]
    .spacing(tokens.spacing.lg)
    .width(Length::Fixed(400.0));

    body.into()
}

fn separator<'a>(tokens: &snora::design::Tokens) -> Element<'a, Message> {
    let border = crate::style::to_iced(tokens.palette.border);
    container(space().height(1))
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| container::Style {
            background: Some(iced::Background::Color(border)),
            ..Default::default()
        })
        .into()
}

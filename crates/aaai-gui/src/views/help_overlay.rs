//! Keyboard shortcuts help overlay (RFC 038).
//!
//! A static modal table listing all keyboard shortcuts active on the main
//! screen.  The overlay (backdrop + centering) is assembled in `App::view()`.

use iced::{
    Element, Length, Padding,
    widget::{column, container, row, text},
};
use rust_i18n::t;

use crate::app::Message;
use snora::design::Tokens;

/// The id of *Close*, the overlay's one control. `App` focuses it when the
/// overlay opens (RFC 110, review 106 item 5).
pub const FIRST_FOCUS_ID: &str = "help-close";

/// Build the help dialog box (without the backdrop overlay).
pub fn view<'a>(tokens: &'a Tokens) -> Element<'a, Message> {
    let title = text(t!("help.title").to_string())
        .size(tokens.typography.title.size)
        .line_height(tokens.typography.title.line_height)
        .font(iced::Font {
            weight: iced::font::Weight::Bold,
            ..Default::default()
        });

    // Column headers
    let header = row![
        text(t!("help.shortcut_label").to_string())
            .size(tokens.typography.label.size)
            .line_height(tokens.typography.label.line_height)
            .font(iced::Font {
                weight: iced::font::Weight::Semibold,
                ..Default::default()
            })
            .width(Length::Fixed(160.0)),
        text(t!("help.action_label").to_string())
            .size(tokens.typography.label.size)
            .line_height(tokens.typography.label.line_height)
            .font(iced::Font {
                weight: iced::font::Weight::Semibold,
                ..Default::default()
            }),
    ]
    .spacing(tokens.spacing.md);

    let separator_border = crate::style::to_iced(tokens.palette.border);
    let separator = container(iced::widget::space().height(1))
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| container::Style {
            background: Some(iced::Background::Color(separator_border)),
            ..Default::default()
        });

    // Shortcut rows — (key_label, action_key)
    let shortcuts: &[(&str, &str)] = &[
        ("Ctrl + S", "help.save"),
        ("Ctrl + R", "help.rerun"),
        ("Ctrl + Z", "help.undo"),
        ("Ctrl + Shift + Z", "help.revert"),
        ("Ctrl + Enter", "help.approve_and_save"),
        ("Ctrl + E", "help.export"),
        ("↑ / ↓", "help.navigate"),
        ("Tab / Shift+Tab", "help.next_control"),
        ("F6 / Shift+F6", "help.cycle_pane"),
        ("/", "help.search"),
        ("?", "help.show_help"),
    ];

    let key_color = crate::style::to_iced(tokens.palette.text_primary);
    let action_color = crate::style::to_iced(tokens.palette.text_secondary);
    let rows: Vec<Element<'_, Message>> = shortcuts
        .iter()
        .map(|(key, action_key)| {
            row![
                text(*key)
                    .size(tokens.typography.label.size)
                    .line_height(tokens.typography.label.line_height)
                    .font(iced::Font::MONOSPACE)
                    .color(key_color)
                    .width(Length::Fixed(160.0)),
                text(t!(*action_key).to_string())
                    .size(tokens.typography.body_small.size)
                    .line_height(tokens.typography.body_small.line_height)
                    .color(action_color),
            ]
            .spacing(tokens.spacing.md)
            .into()
        })
        .collect();

    // Close button
    let close_btn = snora::design::control(
        tokens,
        text(t!("help.close").to_string())
            .size(tokens.typography.label.size)
            .line_height(tokens.typography.label.line_height),
        crate::i18n::layout_direction(),
    )
    .on_press(Message::CloseHelp)
    .id(FIRST_FOCUS_ID)
    .padding(Padding::from([tokens.spacing.sm, tokens.spacing.lg]));

    let body = column![title, separator, header,]
        .extend(rows)
        .push(
            row![iced::widget::space().width(Length::Fill), close_btn,]
                .align_y(iced::Alignment::Center),
        )
        .spacing(tokens.spacing.sm)
        .width(Length::Fixed(380.0));

    body.into()
}

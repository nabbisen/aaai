use super::*;

/// RFC 023 §3.1 — subscription source for drag-and-drop window events.
/// We listen for the three iced window events that bracket a drag:
/// `FileHovered` / `FilesHoveredLeft` / `FileDropped`. The handler in
/// [`App`] decides what to do with the payload (it ignores events while
/// the user is on a screen other than Opening).
pub(super) fn dnd_sub() -> Subscription<Message> {
    iced::event::listen_with(|event, _status, _id| {
        use iced::event::Event;
        use iced::window::Event as WinEvent;
        match event {
            Event::Window(WinEvent::FileHovered(_)) => Some(Message::FileHoverEnter),
            Event::Window(WinEvent::FilesHoveredLeft) => Some(Message::FileHoverLeave),
            Event::Window(WinEvent::FileDropped(p)) => Some(Message::FileDropped(p)),
            _ => None,
        }
    })
}

/// What a key press means to the page: the whole key table, as a plain
/// function of the key, the modifiers and whether any dialog is open.
///
/// RFC 110 §0.9 row 12: the subscription closure cannot capture state, so the
/// table lives here, where a test can call it and the subscription only
/// forwards (`page_key_event`).
///
/// While a dialog is open (`any_modal_open`, RFC 110 §4.3) the table is silent
/// except for Tab and Shift+Tab, which move between the dialog's own controls
/// (snora takes the page out of that order). Every other key, **Escape
/// included**, is `Noop` here: Escape belongs to snora's dialog layer, which
/// publishes `CloseModals`, so there is one dismissal path and not two.
pub(crate) fn page_key_message(
    key: &iced::keyboard::Key,
    modifiers: iced::keyboard::Modifiers,
    any_modal_open: bool,
) -> Message {
    use iced::keyboard::{Key, Modifiers, key::Named};
    if any_modal_open {
        return match key.as_ref() {
            Key::Named(Named::Tab) => Message::Traverse(key.clone(), modifiers),
            _ => Message::Noop,
        };
    }
    match (key.as_ref(), modifiers) {
        (Key::Character("s"), m) if m.contains(Modifiers::CTRL) => Message::SaveDefinition,
        (Key::Character("r"), m) if m.contains(Modifiers::CTRL) => Message::RerunAudit,
        (Key::Character("z"), m) if m.contains(Modifiers::CTRL) && m.contains(Modifiers::SHIFT) => {
            Message::RevertSelectedEntry
        }
        (Key::Character("z"), m) if m.contains(Modifiers::CTRL) => Message::UndoApproval,
        // RFC 005: Ctrl+E → export report
        (Key::Character("e"), m) if m.contains(Modifiers::CTRL) => Message::ExportReport,
        (Key::Named(Named::ArrowDown), _) => Message::SelectNext,
        (Key::Named(Named::ArrowUp), _) => Message::SelectPrev,
        // RFC 106 Unit B, B3 — Tab and Shift+Tab move between controls,
        // through snora (iced binds no Tab itself). They used to cycle the
        // three panes; that moved to F6.
        (Key::Named(Named::Tab), m) => Message::Traverse(key.clone(), m),
        // RFC 106 §5 — F6 / Shift+F6 cycle the panes.
        (Key::Named(Named::F6), m) => match snora::keyboard::cycle_zones(key.clone(), m) {
            Some(cycle) => Message::CycleZones(cycle),
            None => Message::Noop,
        },
        // RFC 005: / key → focus search
        (Key::Character("/"), m) if !m.contains(Modifiers::CTRL) && !m.contains(Modifiers::ALT) => {
            Message::FocusSearch
        }
        // RFC 051 — Ctrl+Enter submits approval (the reason text is trimmed in
        // the handler, so an accidental trailing newline from the
        // text_editor is harmless).
        (Key::Named(Named::Enter), m) if m.contains(Modifiers::CTRL) => Message::ApproveAndSave,
        // Plain Enter is no longer ours (RFC 106 Unit B, B3): it presses the
        // focused control, which is that control's job.
        // RFC 038: ? key → toggle keyboard help overlay
        (Key::Character("?"), _) => Message::ToggleHelp,
        // Escape — handled via EscapeKey to avoid capturing self in the closure
        (Key::Named(Named::Escape), _) => Message::EscapeKey,
        _ => Message::Noop,
    }
}

/// The subscription's mapping of one keyboard event, **with no dialog open**.
/// A plain function and not a closure, because iced identifies a mapped
/// subscription by the function (and rejects a closure that captures).
pub(crate) fn page_key_event(event: iced::keyboard::Event) -> Message {
    match event {
        iced::keyboard::Event::KeyPressed { key, modifiers, .. } => {
            page_key_message(&key, modifiers, false)
        }
        _ => Message::Noop,
    }
}

/// The same, **while a dialog is open**. A second function, because the
/// subscription must pick between two (see `App::subscription`).
pub(crate) fn modal_key_event(event: iced::keyboard::Event) -> Message {
    match event {
        iced::keyboard::Event::KeyPressed { key, modifiers, .. } => {
            page_key_message(&key, modifiers, true)
        }
        _ => Message::Noop,
    }
}

impl App {
    pub(crate) fn subscription(&self) -> Subscription<Message> {
        // Which table listens depends on whether a dialog is open, and iced
        // rejects a closure that captures, so it is one of two functions.
        let kb_sub = if self.any_modal_open() {
            iced::keyboard::listen().map(modal_key_event)
        } else {
            iced::keyboard::listen().map(page_key_event)
        };
        // RFC 021 §3.5 — 30-second wall-clock tick. Only enabled when at
        // least one timestamp is present, so we don't burn CPU re-rendering
        // until the user has actually saved or exported once.
        let needs_tick = self.last_saved_at.is_some() || self.last_reported_at.is_some();
        let time_sub: Subscription<Message> = if needs_tick {
            iced::time::every(std::time::Duration::from_secs(30)).map(|_| Message::RelativeTimeTick)
        } else {
            Subscription::none()
        };

        // RFC 116 §S2 — follow the desktop's light/dark switch.
        let system_theme_sub = iced::system::theme_changes().map(Message::SystemThemeChanged);

        // RFC 110 — the window's size, for the Settings dialog.
        let resize_sub =
            iced::window::resize_events().map(|(_, size)| Message::WindowResized(size));

        Subscription::batch([kb_sub, dnd_sub(), time_sub, system_theme_sub, resize_sub])
    }
}

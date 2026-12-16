use super::*;

/// What a toast may be. **There is no error kind, on purpose** (RFC 115 §S2b D):
/// a message that stays until the reader acts must not be an overlay that can
/// cover a control, so an error is a standing notice in the layout
/// ([`App::push_error`]) and the compiler, not a test, keeps one from being
/// built as a toast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ToastKind {
    Info,
    Success,
}

/// An error that stands until the reader dismisses it: a notice in a region at
/// the top of the body, on every screen, above the screen's own content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandingError {
    pub id: u64,
    pub title: String,
    /// The message, and the hint on its own paragraph when there is one.
    pub body: String,
}

impl App {
    /// A message that goes by itself after its reading time.
    pub(in crate::app) fn push_toast(&mut self, kind: ToastKind, title: &str, body: &str) {
        let id = self.toast_id;
        self.toast_id += 1;
        let intent = match kind {
            ToastKind::Info => ToastIntent::Info,
            ToastKind::Success => ToastIntent::Success,
        };
        self.toasts.push(Toast::new(
            id,
            intent,
            title.to_string(),
            body.to_string(),
            Message::DismissToast(id),
        ));
    }

    /// An error that stays until dismissed. Newest first; an earlier error is
    /// never lost to a later one. Focus does not move: the reader's place stays.
    pub(in crate::app) fn push_error(&mut self, title: &str, body: &str) {
        let id = self.error_id;
        self.error_id += 1;
        self.errors.insert(
            0,
            StandingError {
                id,
                title: title.to_string(),
                body: body.to_string(),
            },
        );
    }

    /// An error with RFC 020's message + hint pattern (RFC 026 §3). The first
    /// paragraph names what happened in user-facing terms; the second, after a
    /// 💡 marker, names what to do next.
    pub(in crate::app) fn push_error_with_hint(&mut self, title: &str, message: &str, hint: &str) {
        self.push_error(title, &format!("{message}\n\n💡 {hint}"));
    }
}

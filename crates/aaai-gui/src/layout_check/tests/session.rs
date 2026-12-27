//! A small runtime for the keyboard checks (RFC 106 Unit B, B5).
//!
//! `iced_test::Simulator` can send events and read the tree, but it cannot run
//! a widget **operation**, and a focus move is one. Since snora 0.77 Tab is
//! not ours: `snora::render` answers the key itself, inside the interface
//! (`press_tab` is a key press and a redraw, nothing more). The dialogs' first
//! focus is still a `Task` holding a focus operation. The real runtime builds
//! the interface, sends events, collects the messages, calls `update`, runs
//! the operations the tasks carry on the next interface, and keeps the
//! widgets' state between frames in a cache. This does exactly that, on the
//! same headless renderer, and nothing else.
//!
//! **What it deliberately does not do:** run a task that is not a widget
//! operation. A `Task::perform` may open a file dialog or start an audit;
//! `run_known_task` is for the few tasks a test names (Tab, the dialog's
//! focus; a window redraw is answered by one), and every other task a message returns is dropped unpolled.

use crate::app::{App, Message};
use iced::{Rectangle, Size, widget::Id};
use iced_test::core::renderer::Headless as _;
use iced_test::{
    core::{Event, Font, Settings, clipboard, mouse, widget, window},
    renderer::Renderer,
    runtime::{UserInterface, task, user_interface::Cache},
    selector::Candidate,
    simulator,
};
use std::sync::{Arc, Mutex};

/// One thing the keyboard can reach, as the tree reports it.
#[derive(Debug, Clone)]
pub(super) struct Control {
    /// The widget id, when the control was given one by name (an unnamed
    /// control gets a fresh unique id on every build, which names nothing).
    pub id: Option<Id>,
    pub bounds: Rectangle,
    /// `bounds` cut to every enclosing scrollable's viewport; `None` when none
    /// of it can be seen.
    pub visible: Option<Rectangle>,
    pub focused: bool,
    /// A `text_input`: it takes keys as text, and is not a snora control.
    pub text_field: bool,
    /// The text inside it, in tree order, joined by a space.
    pub label: String,
}

pub(super) struct Session {
    pub app: App,
    cache: Cache,
    renderer: Renderer,
    size: Size,
}

impl Session {
    pub(super) fn new(mut app: App, size: Size) -> Self {
        super::fonts::install_bundled_only();
        // The runtime tells the application its window's size (RFC 110).
        app.window_resized(size);
        let backend = std::env::var("ICED_TEST_BACKEND").ok();
        let renderer = iced_test::futures::futures::executor::block_on(Renderer::new(
            Font::with_name("Fira Sans"),
            Settings::default().default_text_size,
            backend.as_deref(),
        ))
        .expect("create the headless renderer");
        let mut s = Session {
            app,
            cache: Cache::default(),
            renderer,
            size,
        };
        s.settle();
        s
    }

    /// Build the interface from the app's current state, run `f` on it, and
    /// keep the widgets' state for the next build.
    fn with_ui<R>(
        &mut self,
        f: impl FnOnce(&mut UserInterface<'_, Message, iced::Theme, Renderer>, &mut Renderer) -> R,
    ) -> R {
        let cache = std::mem::take(&mut self.cache);
        let mut ui = UserInterface::build(self.app.view(), self.size, cache, &mut self.renderer);
        let out = f(&mut ui, &mut self.renderer);
        self.cache = ui.into_cache();
        out
    }

    /// Send one redraw, as the runtime does after every update, so widgets
    /// that settle on a frame (focus after a rebuild) have done so.
    pub(super) fn settle(&mut self) {
        let mut sink = Vec::new();
        self.with_ui(|ui, r| {
            let _ = ui.update(
                &[Event::Window(window::Event::RedrawRequested(
                    std::time::Instant::now(),
                ))],
                mouse::Cursor::Unavailable,
                r,
                &mut clipboard::Null,
                &mut sink,
            );
        });
        // A redraw publishes nothing the checks care about.
    }

    /// Press and release `key` into the interface; return what it published.
    pub(super) fn tap(&mut self, key: iced::keyboard::Key) -> Vec<Message> {
        let events: Vec<Event> = simulator::tap_key(key, None).collect();
        let mut messages = Vec::new();
        self.with_ui(|ui, r| {
            let _ = ui.update(
                &events,
                mouse::Cursor::Unavailable,
                r,
                &mut clipboard::Null,
                &mut messages,
            );
        });
        messages
    }

    /// Tab (or Shift+Tab) as the window delivers it, with the redraw the
    /// runtime sends after it. **snora's `render` answers the key itself**
    /// (0.77): the application wires nothing, so this is a key press into the
    /// interface and no `Message` of ours.
    pub(super) fn press_tab(&mut self, shift: bool) {
        use iced::keyboard::{Key, Modifiers, key::Named};
        let mods = if shift {
            Modifiers::SHIFT
        } else {
            Modifiers::empty()
        };
        let messages = self.press(Key::Named(Named::Tab), mods);
        self.deliver(messages);
    }

    /// Press `key` with `modifiers` as the window would deliver it, and return
    /// what the application receives (RFC 110 §0.9 rows 12 and 13).
    ///
    /// Two routes, as in the real runtime: the interface's widgets see the key
    /// first (a snora `OnEscape`, a focused control), and **only an event they
    /// left `Ignored`** reaches the keyboard subscription
    /// (`iced::keyboard::listen` filters on exactly that), whose key table then
    /// maps it. Both routes' messages are returned, widgets first.
    pub(super) fn press(
        &mut self,
        key: iced::keyboard::Key,
        modifiers: iced::keyboard::Modifiers,
    ) -> Vec<Message> {
        use iced::keyboard::Event as Kb;
        let pressed = Kb::KeyPressed {
            key: key.clone(),
            modified_key: key.clone(),
            physical_key: iced::keyboard::key::Physical::Unidentified(
                iced::keyboard::key::NativeCode::Unidentified,
            ),
            location: iced::keyboard::Location::Standard,
            modifiers,
            repeat: false,
            text: None,
        };
        let events = [Event::Keyboard(pressed.clone())];
        let mut messages = Vec::new();
        let statuses = self.with_ui(|ui, r| {
            ui.update(
                &events,
                mouse::Cursor::Unavailable,
                r,
                &mut clipboard::Null,
                &mut messages,
            )
            .1
        });
        if statuses
            .iter()
            .all(|s| matches!(s, iced::event::Status::Ignored))
        {
            messages.push(self.app.subscription_key_event(pressed));
        }
        messages
    }

    /// A left click at `at`, into the interface; what it published.
    pub(super) fn click_at(&mut self, at: iced::Point) -> Vec<Message> {
        let events: Vec<Event> = simulator::click().collect();
        let mut messages = Vec::new();
        self.with_ui(|ui, r| {
            let _ = ui.update(
                &events,
                mouse::Cursor::Available(at),
                r,
                &mut clipboard::Null,
                &mut messages,
            );
        });
        messages
    }

    /// Every widget id the tree names, as `Debug` strings, with its bounds:
    /// containers, focus targets, scrollables, texts, text inputs.
    pub(super) fn named(&mut self) -> Vec<(String, Rectangle)> {
        struct Ids(Arc<Mutex<Vec<(String, Rectangle)>>>);
        impl iced_test::Selector for Ids {
            type Output = ();
            fn select(&mut self, c: Candidate<'_>) -> Option<()> {
                let (id, bounds) = match c {
                    Candidate::Container { id, bounds, .. }
                    | Candidate::Focusable { id, bounds, .. }
                    | Candidate::Scrollable { id, bounds, .. }
                    | Candidate::TextInput { id, bounds, .. }
                    | Candidate::Text { id, bounds, .. }
                    | Candidate::Custom { id, bounds, .. } => (id, bounds),
                };
                if let Some(id) = id {
                    self.0.lock().unwrap().push((format!("{id:?}"), bounds));
                }
                None
            }
            fn description(&self) -> String {
                "every named widget".into()
            }
        }
        let out: Arc<Mutex<Vec<(String, Rectangle)>>> = Arc::default();
        let mut op = <Ids as iced_test::Selector>::find(Ids(out.clone()));
        self.with_ui(|ui, r| ui.operate(r, &mut widget::operation::black_box(&mut op)));
        out.lock().unwrap().clone()
    }

    /// Give the app its messages, one by one, **dropping every task they
    /// return unpolled**, then let the interface settle on the new state.
    pub(super) fn deliver(&mut self, messages: Vec<Message>) {
        for m in messages {
            drop(self.app.update(m));
        }
        self.settle();
    }

    /// Give the app one message and run the **widget operations** its task
    /// carries. Only for a message whose task is known to be only that (Tab, a
    /// dialog's focus): anything else may be a real side effect.
    pub(super) fn run_known_task(&mut self, message: Message) {
        use iced_test::futures::futures::StreamExt;
        let task = self.app.update(message);
        let Some(mut stream) = task::into_stream(task) else {
            self.settle();
            return;
        };
        while let Some(action) = iced_test::futures::futures::executor::block_on(stream.next()) {
            match action {
                iced_test::runtime::Action::Widget(mut op) => {
                    // A focus move is two passes (find where focus is, then
                    // move it): the first pass hands back the second as a
                    // chain, which the real runtime runs in a loop.
                    loop {
                        self.with_ui(|ui, r| ui.operate(r, &mut *op));
                        match op.finish() {
                            widget::operation::Outcome::Chain(next) => op = next,
                            _ => break,
                        }
                    }
                }
                // snora 0.69 ends every focus move with `RedrawAll`
                // (`then_redraw`), and scrolls the focused control into view
                // **at that redraw**, inside its `Inert`. The runtime answers
                // it by redrawing every window, which for one window is one
                // `RedrawRequested`: exactly what `settle` sends. It is run,
                // not skipped: dropped, this harness would stop seeing the
                // behaviour that Unit C exists to adopt (RFC 106 Unit C, C1).
                iced_test::runtime::Action::Window(
                    iced_test::runtime::window::Action::RedrawAll,
                ) => {
                    self.settle();
                }
                other => {
                    panic!(
                        "a task a test runs may only carry widget operations and a redraw, \
                         got {other:?}"
                    )
                }
            }
        }
        self.settle();
    }

    /// Every focus target and its bounds, in tree order (which is Tab order).
    pub(super) fn controls(&mut self) -> Vec<Control> {
        struct Rec {
            texts: Arc<Mutex<Vec<(Rectangle, String)>>>,
            controls: Arc<Mutex<Vec<Control>>>,
            inputs: Arc<Mutex<Vec<Rectangle>>>,
        }
        impl iced_test::Selector for Rec {
            type Output = ();
            fn select(&mut self, c: Candidate<'_>) -> Option<()> {
                match c {
                    Candidate::Text {
                        bounds, content, ..
                    } => self
                        .texts
                        .lock()
                        .unwrap()
                        .push((bounds, content.to_string())),
                    Candidate::Focusable {
                        id,
                        bounds,
                        visible_bounds,
                        state,
                    } => self.controls.lock().unwrap().push(Control {
                        id: id.cloned(),
                        bounds,
                        visible: visible_bounds,
                        focused: state.is_focused(),
                        text_field: false,
                        label: String::new(),
                    }),
                    Candidate::TextInput { bounds, .. } => self.inputs.lock().unwrap().push(bounds),
                    _ => {}
                }
                None
            }
            fn description(&self) -> String {
                "every text and focus target".into()
            }
        }
        let texts: Arc<Mutex<Vec<(Rectangle, String)>>> = Arc::default();
        let controls: Arc<Mutex<Vec<Control>>> = Arc::default();
        let inputs: Arc<Mutex<Vec<Rectangle>>> = Arc::default();
        {
            let rec = Rec {
                texts: texts.clone(),
                controls: controls.clone(),
                inputs: inputs.clone(),
            };
            let mut op = <Rec as iced_test::Selector>::find(rec);
            self.with_ui(|ui, r| ui.operate(r, &mut widget::operation::black_box(&mut op)));
        }
        let texts = texts.lock().unwrap().clone();
        let mut out = controls.lock().unwrap().clone();
        let inputs = inputs.lock().unwrap().clone();
        for c in &mut out {
            c.text_field = inputs.iter().any(|b| {
                (b.x - c.bounds.x).abs() < 0.5
                    && (b.y - c.bounds.y).abs() < 0.5
                    && (b.width - c.bounds.width).abs() < 0.5
            });
            c.label = texts
                .iter()
                .filter(|(b, _)| {
                    b.x >= c.bounds.x - 0.5
                        && b.y >= c.bounds.y - 0.5
                        && b.x + b.width <= c.bounds.x + c.bounds.width + 0.5
                        && b.y + b.height <= c.bounds.y + c.bounds.height + 0.5
                })
                .map(|(_, t)| t.as_str())
                .collect::<Vec<_>>()
                .join(" ");
        }
        out
    }

    /// The one control that has focus, if any.
    pub(super) fn focused(&mut self) -> Option<Control> {
        let mut f: Vec<Control> = self.controls().into_iter().filter(|c| c.focused).collect();
        assert!(f.len() <= 1, "two controls report focus: {f:?}");
        f.pop()
    }
}

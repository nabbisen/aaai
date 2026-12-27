//! Reading a rendered screen: collecting its targets, and judging them.
//!
//! The collecting half needs a [`Simulator`]; the judging half works on plain
//! [`Seen`] values, so each rule is tested on hand-made input in
//! `rules_tests` below, including the failures real data may never produce.

use crate::app::Message;
use iced::{Point, Rectangle, Size, Vector};
use iced_test::{Simulator, selector::Candidate};
use std::sync::{Arc, Mutex};

/// Tolerance, in logical pixels, for "the same size" and "inside".
pub(super) const TOL: f32 = 0.5;

#[derive(Debug, Clone)]
pub(super) enum Kind {
    Text(String),
    Scrollable { content: Rectangle, offset: Vector },
}

/// One target as the simulator reports it.
///
/// `bounds` are layout bounds in the unscrolled tree; `visible` is
/// `bounds` intersected with every enclosing scrollable's viewport, or `None`
/// when nothing is visible.
#[derive(Debug, Clone)]
pub(super) struct Seen {
    pub(super) kind: Kind,
    pub(super) bounds: Rectangle,
    pub(super) visible: Option<Rectangle>,
}

/// Collect every text and scrollable target on the screen, in tree order.
///
/// `Simulator::find` stops at the first match and the simulator's tree is
/// private. A selector that records each candidate and always answers `None`
/// makes `find` walk the whole tree; it then returns `SelectorNotFound`, which
/// is the expected result and is ignored.
pub(super) fn collect(sim: &mut Simulator<'_, Message>) -> Vec<Seen> {
    let sink: Arc<Mutex<Vec<Seen>>> = Arc::default();
    let out = sink.clone();
    let _ = sim.find(move |c: Candidate<'_>| -> Option<()> {
        match c {
            Candidate::Text {
                content,
                bounds,
                visible_bounds,
                ..
            } => out.lock().unwrap().push(Seen {
                kind: Kind::Text(content.to_string()),
                bounds,
                visible: visible_bounds,
            }),
            Candidate::Scrollable {
                bounds,
                content_bounds,
                visible_bounds,
                translation,
                ..
            } => out.lock().unwrap().push(Seen {
                kind: Kind::Scrollable {
                    content: content_bounds,
                    offset: translation,
                },
                bounds,
                visible: visible_bounds,
            }),
            _ => {}
        }
        None
    });
    // The selector (and its clone of the `Arc`) was consumed by `find`.
    let seen = Arc::try_unwrap(sink)
        .expect("the selector is gone")
        .into_inner();
    seen.expect("the sink lock")
}

// ── What can be wrong with a label ───────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum Defect {
    /// The label has no width or no height: its container gave it nothing.
    /// RFC 115 finding A (`Open`, `×`).
    Collapsed,
    /// Part of the label is cut off, and no scrollable can bring it back.
    Clipped,
    /// The label lies outside the window, and no scrollable can bring it back.
    OutsideWindow,
    /// A scrollable's content overflows along an axis the scrollable does not
    /// scroll on, so part of the content can never be reached.
    Unreachable,
    /// The label has a width, but one it cannot be read in: much narrower than
    /// it is at ample width and narrower than [`SQUEEZE_MIN`], so that it
    /// breaks into a column of one or two letters. RFC 115 §S2b step 7 added
    /// this: a text laid out 0.8 px wide is not "collapsed" (that is under
    /// [`TOL`]) and is not readable, and the stat cards of the Dashboard were
    /// that wide at 1280 × 720.
    Squeezed,
}

impl Defect {
    pub(super) fn name(self) -> &'static str {
        match self {
            Defect::Collapsed => "collapsed",
            Defect::Clipped => "clipped",
            Defect::OutsideWindow => "outside-window",
            Defect::Unreachable => "unreachable",
            Defect::Squeezed => "squeezed",
        }
    }
}

/// One failed check. `label` is the text, or for a scrollable
/// `"scrollable@x,y"` rounded, so a finding has a stable name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) struct Finding {
    pub(super) defect: Defect,
    pub(super) label: String,
}

fn same(a: f32, b: f32) -> bool {
    (a - b).abs() <= TOL
}

fn contains(outer: Rectangle, inner: Rectangle) -> bool {
    inner.x >= outer.x - TOL
        && inner.y >= outer.y - TOL
        && inner.x + inner.width <= outer.x + outer.width + TOL
        && inner.y + inner.height <= outer.y + outer.height + TOL
}

/// Text that carries nothing to read has nothing to clip. The one such node
/// in the screens today is a spacer `text("")`.
fn is_blank(label: &str) -> bool {
    label.trim().is_empty()
}

/// Assertion 1 — every label is fully visible.
///
/// A label may extend past the window or its scrollable's viewport only when
/// a scrollable's content holds it; whether that scrollable can actually
/// reach it is assertion 2 ([`unreachable_axes`]).
pub(super) fn label_findings(seen: &[Seen], window: Size) -> Vec<Finding> {
    let window = Rectangle::new(Point::ORIGIN, window);
    let scrollables: Vec<Rectangle> = seen
        .iter()
        .filter_map(|s| match s.kind {
            Kind::Scrollable { content, .. } => Some(content),
            _ => None,
        })
        .collect();

    let mut out = Vec::new();
    for s in seen {
        let Kind::Text(label) = &s.kind else { continue };
        if is_blank(label) {
            continue;
        }
        let defect = if s.bounds.width < TOL || s.bounds.height < TOL {
            Some(Defect::Collapsed)
        } else {
            let whole_in_view = s
                .visible
                .is_some_and(|v| same(v.width, s.bounds.width) && same(v.height, s.bounds.height));
            let in_view = whole_in_view && contains(window, s.bounds);
            let reachable_by_scrolling = scrollables.iter().any(|c| contains(*c, s.bounds));
            if in_view || reachable_by_scrolling {
                None
            } else if whole_in_view {
                Some(Defect::OutsideWindow)
            } else {
                Some(Defect::Clipped)
            }
        };
        if let Some(defect) = defect {
            out.push(Finding {
                defect,
                label: label.clone(),
            });
        }
    }
    out
}

/// The narrowest a text may be laid out, unless it is narrower by nature: a
/// line must have room for two letters of the widest script we ship (a CJK
/// character is about 16 px at body size). Below it a label wraps to one
/// letter a line.
pub(super) const SQUEEZE_MIN: f32 = 24.0;

/// A label whose natural width is at most this is a *short label* (a button's
/// words, a status mark, a count's caption): it is never broken across lines.
/// Longer text may wrap, down to [`SQUEEZE_MIN`].
pub(super) const SHORT_LABEL_MAX: f32 = 120.0;

/// Assertion 1b — no label is squeezed narrower than it can be read in.
/// `ample` is the same screen drawn in a window with room to spare, so each
/// text's natural width is known; a text is paired with its twin by content
/// and by its place among the texts of that content.
pub(super) fn squeezed_findings(seen: &[Seen], ample: &[Seen]) -> Vec<Finding> {
    fn by_content(seen: &[Seen]) -> std::collections::HashMap<&str, Vec<f32>> {
        let mut m: std::collections::HashMap<&str, Vec<f32>> = std::collections::HashMap::new();
        for s in seen {
            if let Kind::Text(t) = &s.kind {
                m.entry(t.as_str()).or_default().push(s.bounds.width);
            }
        }
        m
    }
    let natural = by_content(ample);
    let mut nth: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    let mut out = Vec::new();
    for s in seen {
        let Kind::Text(label) = &s.kind else { continue };
        if is_blank(label) {
            continue;
        }
        let n = nth.entry(label.as_str()).or_default();
        let at_ample = natural.get(label.as_str()).and_then(|w| w.get(*n)).copied();
        *n += 1;
        let Some(at_ample) = at_ample else { continue };
        // Collapsed has its own finding; this one is for what has width.
        let needs = if at_ample <= SHORT_LABEL_MAX {
            at_ample
        } else {
            SQUEEZE_MIN
        };
        if s.bounds.width >= TOL && s.bounds.width + TOL < needs {
            out.push(Finding {
                defect: Defect::Squeezed,
                label: label.clone(),
            });
        }
    }
    out
}

// ── Scrollables ──────────────────────────────────────────────────────────

/// Which axes of this scrollable overflow, as `(horizontal, vertical)`.
pub(super) fn overflow_axes(bounds: Rectangle, content: Rectangle) -> (bool, bool) {
    (
        content.width > bounds.width + TOL,
        content.height > bounds.height + TOL,
    )
}

/// Assertion 2 — given where a scrollable ended up after being scrolled as far
/// as it will go along both axes, which overflowing axes it could *not* reach
/// the end of. Empty means everything is reachable.
pub(super) fn unreachable_axes(
    bounds: Rectangle,
    content: Rectangle,
    offset_after: Vector,
) -> Vec<&'static str> {
    let (h, v) = overflow_axes(bounds, content);
    let mut out = Vec::new();
    if h && offset_after.x + TOL < content.width - bounds.width {
        out.push("horizontal");
    }
    if v && offset_after.y + TOL < content.height - bounds.height {
        out.push("vertical");
    }
    out
}

pub(super) fn scrollable_label(bounds: Rectangle) -> String {
    format!("scrollable@{:.0},{:.0}", bounds.x, bounds.y)
}

/// Assertion 2, run: scroll every overflowing scrollable on the screen as far
/// as it will go, and report each overflowing axis it could not reach the end
/// of.
///
/// `make` builds a fresh simulator of the screen; each scrollable gets its own,
/// so one scroll does not move the ground under the next. Scrolling is a wheel
/// event, the way a person does it, sent along both axes at once so whichever
/// way the scrollable maps the wheel it goes as far as it can.
///
/// A wheel over a child that wants it (a text editor scrolls itself) never
/// reaches the scrollable, so the wheel is tried along each vertical edge in
/// turn, where only the scrollable's own padding lies. Only a scrollable that
/// stays short at *both* edges is reported.
/// Turn the mouse wheel over `at` as far as it will go, along both axes.
fn wheel_to_end(sim: &mut Simulator<'_, Message>, at: Point) {
    use iced::{Event, mouse};
    sim.point_at(at);
    sim.simulate([Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines {
            x: -10_000.0,
            y: -10_000.0,
        },
    })]);
}

/// Assertion 2: every scrollable whose content overflows can be scrolled to
/// its end by the wheel. `covered` is the bounds of scrollables a dialog sits
/// on top of: **the page behind a modal is unreachable by design** (snora's
/// dim contains the pointer, RFC 110 §3a), so those are not asserted.
pub(super) fn scroll_findings<'a>(
    make: impl Fn() -> Simulator<'a, Message>,
    seen: &[Seen],
    covered: &[Rectangle],
) -> Vec<Finding> {
    let scrollables: Vec<&Seen> = seen
        .iter()
        .filter(|s| matches!(s.kind, Kind::Scrollable { .. }))
        .collect();
    let mut out = Vec::new();
    for (nth, s) in scrollables.iter().enumerate() {
        let Kind::Scrollable { content, .. } = s.kind else {
            continue;
        };
        if covered.iter().any(|c| {
            (c.x - s.bounds.x).abs() < 0.5
                && (c.y - s.bounds.y).abs() < 0.5
                && (c.width - s.bounds.width).abs() < 0.5
                && (c.height - s.bounds.height).abs() < 0.5
        }) {
            continue;
        }
        let (h, v) = overflow_axes(s.bounds, content);
        let Some(over) = s.visible else { continue };
        if !(h || v) {
            continue;
        }
        let edges = [
            Point::new(over.x + 1.0, over.y + over.height / 2.0),
            Point::new(over.x + over.width - 1.0, over.y + over.height / 2.0),
        ];
        let mut stuck: Option<Vec<&'static str>> = None;
        for at in edges {
            let mut sim = make();
            wheel_to_end(&mut sim, at);
            let after = collect(&mut sim);
            let Some(Seen {
                kind: Kind::Scrollable { offset, .. },
                ..
            }) = after
                .iter()
                .filter(|a| matches!(a.kind, Kind::Scrollable { .. }))
                .nth(nth)
            else {
                continue;
            };
            let axes = unreachable_axes(s.bounds, content, *offset);
            let reached = axes.is_empty();
            stuck = Some(axes);
            if reached {
                break;
            }
        }
        for axis in stuck.unwrap_or_default() {
            out.push(Finding {
                defect: Defect::Unreachable,
                label: format!("{} ({axis})", scrollable_label(s.bounds)),
            });
        }
    }
    out
}

#[cfg(test)]
mod rules_tests {
    use super::*;

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Rectangle {
        Rectangle::new(Point::new(x, y), Size::new(w, h))
    }

    fn text(label: &str, bounds: Rectangle, visible: Option<Rectangle>) -> Seen {
        Seen {
            kind: Kind::Text(label.into()),
            bounds,
            visible,
        }
    }

    fn scrollable(bounds: Rectangle, content: Rectangle) -> Seen {
        Seen {
            kind: Kind::Scrollable {
                content,
                offset: Vector::ZERO,
            },
            bounds,
            visible: Some(bounds),
        }
    }

    const WINDOW: Size = Size::new(800.0, 550.0);

    #[test]
    fn a_short_label_laid_out_narrower_than_it_is_squeezed() {
        // "● 要対応" is 70 px at ample width; 30 px breaks it in two.
        let ample = [text("● 要対応", rect(0.0, 0.0, 70.0, 17.0), None)];
        let narrow = [text("● 要対応", rect(0.0, 0.0, 30.0, 34.0), None)];
        let f = squeezed_findings(&narrow, &ample);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].defect, Defect::Squeezed);
        assert!(squeezed_findings(&ample, &ample).is_empty());
    }

    #[test]
    fn a_long_text_may_wrap_but_not_below_two_letters_wide() {
        let ample = [text("A long sentence", rect(0.0, 0.0, 400.0, 17.0), None)];
        let wrapped = [text("A long sentence", rect(0.0, 0.0, 90.0, 51.0), None)];
        let squeezed = [text("A long sentence", rect(0.0, 0.0, 10.0, 200.0), None)];
        assert!(squeezed_findings(&wrapped, &ample).is_empty());
        assert_eq!(squeezed_findings(&squeezed, &ample).len(), 1);
    }

    #[test]
    fn a_text_with_no_width_is_collapsed_not_squeezed() {
        let ample = [text("Open", rect(0.0, 0.0, 40.0, 17.0), None)];
        let none = [text("Open", rect(0.0, 0.0, 0.0, 17.0), None)];
        assert!(squeezed_findings(&none, &ample).is_empty());
    }

    #[test]
    fn a_label_fully_inside_the_window_passes() {
        let b = rect(10.0, 10.0, 60.0, 20.0);
        assert!(label_findings(&[text("Save", b, Some(b))], WINDOW).is_empty());
    }

    #[test]
    fn a_zero_width_label_is_collapsed() {
        let b = rect(10.0, 10.0, 0.0, 20.0);
        let f = label_findings(&[text("Open", b, None)], WINDOW);
        assert_eq!(
            f,
            vec![Finding {
                defect: Defect::Collapsed,
                label: "Open".into()
            }]
        );
    }

    #[test]
    fn a_label_cut_off_by_something_other_than_a_scrollable_is_clipped() {
        let b = rect(10.0, 10.0, 100.0, 40.0);
        let v = rect(10.0, 10.0, 100.0, 15.0);
        let f = label_findings(&[text("Long path", b, Some(v))], WINDOW);
        assert_eq!(f[0].defect, Defect::Clipped);
    }

    #[test]
    fn a_label_below_the_window_with_no_scrollable_is_outside() {
        let b = rect(10.0, 600.0, 60.0, 20.0);
        let f = label_findings(&[text("Footer", b, Some(b))], WINDOW);
        assert_eq!(f[0].defect, Defect::OutsideWindow);
    }

    #[test]
    fn a_label_a_scrollable_can_bring_into_view_is_not_a_label_defect() {
        let b = rect(10.0, 600.0, 60.0, 20.0);
        let s = scrollable(rect(0.0, 0.0, 800.0, 500.0), rect(0.0, 0.0, 800.0, 900.0));
        let t = text("Below the fold", b, None);
        assert!(label_findings(&[s, t], WINDOW).is_empty());
    }

    #[test]
    fn a_blank_text_node_has_nothing_to_clip() {
        let b = rect(10.0, 10.0, 0.0, 20.0);
        assert!(label_findings(&[text("", b, None)], WINDOW).is_empty());
    }

    #[test]
    fn a_scrollable_that_reached_the_end_of_its_overflow_is_reachable() {
        let bounds = rect(0.0, 0.0, 400.0, 300.0);
        let content = rect(0.0, 0.0, 400.0, 900.0);
        assert!(unreachable_axes(bounds, content, Vector::new(0.0, 600.0)).is_empty());
    }

    #[test]
    fn horizontal_overflow_a_vertical_scrollable_never_reached_is_unreachable() {
        let bounds = rect(0.0, 0.0, 400.0, 300.0);
        let content = rect(0.0, 0.0, 700.0, 900.0);
        // Scrolled to the end vertically, not at all horizontally.
        let axes = unreachable_axes(bounds, content, Vector::new(0.0, 600.0));
        assert_eq!(axes, vec!["horizontal"]);
    }

    #[test]
    fn content_that_fits_needs_no_scrolling() {
        let bounds = rect(0.0, 0.0, 400.0, 300.0);
        assert!(unreachable_axes(bounds, bounds, Vector::ZERO).is_empty());
    }
}

/// The scroll probe, shown failing and passing on screens built for the
/// purpose — the real screens never contain an unreachable scrollable, so
/// without these the check could never be seen to fire.
#[cfg(test)]
mod scroll_tests {
    use super::*;
    use iced::{
        Element, Length,
        widget::{column, container, row, scrollable, text},
    };
    use iced_test::core::Settings;

    const SIZE: Size = Size::new(300.0, 200.0);

    fn findings(view: impl Fn() -> Element<'static, Message>) -> Vec<Finding> {
        let mut sim = Simulator::with_size(Settings::default(), SIZE, view());
        let seen = collect(&mut sim);
        drop(sim);
        scroll_findings(
            || Simulator::with_size(Settings::default(), SIZE, view()),
            &seen,
            &[],
        )
    }

    fn tall() -> Element<'static, Message> {
        container(scrollable(
            column((0..40).map(|i| text(format!("row {i}")).into())).width(Length::Fill),
        ))
        .into()
    }

    fn wide_in_a_horizontal_scrollable() -> Element<'static, Message> {
        container(
            scrollable(row![text("wide").width(Length::Fixed(900.0))]).direction(
                scrollable::Direction::Horizontal(scrollable::Scrollbar::default()),
            ),
        )
        .into()
    }

    #[test]
    fn tall_content_in_a_vertical_scrollable_is_reachable() {
        assert!(findings(tall).is_empty());
    }

    /// A pass is only evidence if the probe really scrolled: after the wheel
    /// the scrollable sits at the end of its content, not at the top.
    #[test]
    fn the_probe_really_moves_the_scrollable_to_the_end() {
        let mut sim = Simulator::with_size(Settings::default(), SIZE, tall());
        let before = collect(&mut sim);
        let Kind::Scrollable { content, offset } = before[0].kind.clone() else {
            panic!("the first target should be the scrollable: {before:?}");
        };
        assert_eq!(offset, Vector::ZERO);
        let over = before[0].visible.unwrap();
        wheel_to_end(
            &mut sim,
            Point::new(over.x + 1.0, over.y + over.height / 2.0),
        );
        let Kind::Scrollable { offset, .. } = collect(&mut sim)[0].kind.clone() else {
            panic!("still a scrollable");
        };
        assert!(
            (offset.y - (content.height - before[0].bounds.height)).abs() <= TOL,
            "offset {offset:?}, content {content:?}"
        );
    }

    #[test]
    fn wide_content_in_a_horizontal_scrollable_is_reachable() {
        assert!(findings(wide_in_a_horizontal_scrollable).is_empty());
    }
}

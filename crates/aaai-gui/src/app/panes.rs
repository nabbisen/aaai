//! The three panes' minimum widths, and the window minimum that follows from
//! them (RFC 115 §S2b step 7, item E).
//!
//! **The smallest window is a size the app works at.** Each pane has a minimum
//! width: the width at which its content shows every label in full, in every
//! language. They are named here and nowhere else. The window's minimum width
//! is their sum plus the grid's two gaps, and `main.rs` hands it to the window
//! system. The layout matrix's smallest window *is* this size, so what the
//! matrix proves clean is what a reader can reach.
//!
//! The constants are measured, not guessed: `layout_check::tests::minimum`
//! fails if a pane is not clean at its minimum, and fails if a pane is still
//! clean four pixels below it (a minimum that has gone slack).
//!
//! Dragging a divider cannot squeeze a pane below its minimum, and neither can
//! the window: `PaneGrid::min_size` is one number for every pane, so the
//! clamping is ours, in [`fit`] and [`clamp_drag`].

use super::state::PaneKind;
use iced::widget::pane_grid::{self, Axis, Node, Split, State};

/// The gap between two panes. The grid is drawn with this spacing.
pub(crate) const PANE_SPACING: f32 = 4.0;

/// The file tree's minimum width: the width at which its words are shown in
/// full **and a Tab stop on a long file name is whole on screen** at the
/// smallest height (review 112). A tree row wraps its name, so it grows as the
/// tree narrows; at 164 px the matrix's long name made a row 235 px tall in a
/// viewport of about 100, which no scroll can show whole. The width at which
/// it first fits is 248 px (247 fails); 250 leaves two. The window's own
/// minimum is the toolbar's, so this costs it nothing.
pub(crate) const TREE_MIN_W: f32 = 250.0;
/// The middle pane's (the Dashboard, or the diff of the selected entry).
pub(crate) const DIFF_MIN_W: f32 = 264.0;
/// The inspector's.
pub(crate) const INSPECTOR_MIN_W: f32 = 240.0;

/// What the three panes need, in order, left to right.
pub(crate) const MIN_WIDTHS: [f32; 3] = [TREE_MIN_W, DIFF_MIN_W, INSPECTOR_MIN_W];

/// The toolbar's minimum width: the width at which the toolbar, its status
/// mark, the filter bar and the bottom bar show every label, in every
/// language. snora 0.74 made every labelled control 44 px wider, and the
/// Japanese status mark (● 要対応) is the last thing to fit. **The toolbar stays
/// on one line**: a toolbar whose buttons move between lines with the window
/// is harder to learn than a window that will not shrink further (snora 0.76
/// does not wrap a row of our own, and the guide says so).
pub(crate) const TOOLBAR_MIN_W: f32 = 876.0;

/// The window's minimum width: the widest of what the panes need (their
/// minimums and the grid's two gaps) and what the toolbar needs.
pub(crate) const MIN_WINDOW_W: f32 = {
    let panes = TREE_MIN_W + DIFF_MIN_W + INSPECTOR_MIN_W + 2.0 * PANE_SPACING;
    if panes > TOOLBAR_MIN_W {
        panes
    } else {
        TOOLBAR_MIN_W
    }
};

/// The Main screen's minimum height with **no error standing**: the toolbar,
/// the filter bar, the bottom bar and a pane tall enough to show every label,
/// measured at `MIN_WINDOW_W` **with the status legend open** (it is drawn
/// inline under the filter bar, 152 px tall, and is the tallest the chrome
/// gets; without it the number is 356).
pub(crate) const MAIN_MIN_H: f32 = 508.0;

/// What the error region is always guaranteed: one notice at the minimum
/// width, whole. A longer message scrolls inside the region.
pub(crate) const ERROR_FLOOR_H: f32 = 152.0;

/// The window's minimum height: the Main screen's, and the room one error
/// needs, so that an error that stands can always be seen.
pub(crate) const MIN_WINDOW_H: f32 = MAIN_MIN_H + ERROR_FLOOR_H;

/// The smallest window the application works in, and the smallest cell of the
/// layout matrix (one constant, read by `main.rs` and by the harness).
pub(crate) const MIN_WINDOW: iced::Size = iced::Size::new(MIN_WINDOW_W, MIN_WINDOW_H);

/// The most height the error region may take in a window `window_h` tall:
/// what is left once the panes keep their minimum height. Beyond it the region
/// scrolls inside itself. One constant chain, no percentage.
pub(crate) fn error_region_max_h(window_h: f32) -> f32 {
    (window_h - MAIN_MIN_H).max(ERROR_FLOOR_H)
}

/// The two dividers of the Main screen's grid: the tree against the rest, and
/// the middle pane against the inspector. `None` before the grid is built.
pub(crate) fn dividers(panes: &State<PaneKind>) -> Option<(Split, Split)> {
    let Node::Split {
        id: outer,
        axis: Axis::Vertical,
        b,
        ..
    } = panes.layout()
    else {
        return None;
    };
    let Node::Split {
        id: inner,
        axis: Axis::Vertical,
        ..
    } = &**b
    else {
        return None;
    };
    Some((*outer, *inner))
}

/// The three panes' widths in a grid `total` wide, as `PaneGrid` lays them out
/// (it rounds each left edge to a whole pixel).
pub(crate) fn widths(panes: &State<PaneKind>, total: f32) -> Option<[f32; 3]> {
    let Node::Split {
        ratio: outer, b, ..
    } = panes.layout()
    else {
        return None;
    };
    let Node::Split { ratio: inner, .. } = &**b else {
        return None;
    };
    let tree = (total * outer - PANE_SPACING / 2.0).round();
    let rest = total - tree - PANE_SPACING;
    let diff = (rest * inner - PANE_SPACING / 2.0).round();
    Some([tree, diff, rest - diff - PANE_SPACING])
}

/// Lay the grid out with exactly these widths in a grid `total` wide.
pub(crate) fn set_widths(panes: &mut State<PaneKind>, total: f32, w: [f32; 3]) {
    let Some((outer, inner)) = dividers(panes) else {
        return;
    };
    panes.resize(outer, (w[0] + PANE_SPACING / 2.0) / total);
    let rest = total - w[0] - PANE_SPACING;
    panes.resize(inner, (w[1] + PANE_SPACING / 2.0) / rest);
}

/// Raise every pane to its minimum, taking what that costs from the panes that
/// have room to spare in proportion to it. A grid narrower than the three
/// minimums cannot be fitted and gets them exactly: the window's own minimum
/// stops that from happening.
pub(crate) fn fit(panes: &mut State<PaneKind>, total: f32) {
    let Some(mut w) = widths(panes, total) else {
        return;
    };
    let available = total - 2.0 * PANE_SPACING;
    if available <= MIN_WIDTHS.iter().sum::<f32>() {
        set_widths(panes, total, MIN_WIDTHS);
        return;
    }
    let mut short = 0.0;
    for (w, min) in w.iter_mut().zip(MIN_WIDTHS) {
        if *w < min {
            short += min - *w;
            *w = min;
        }
    }
    if short > 0.0 {
        let slack: f32 = w.iter().zip(MIN_WIDTHS).map(|(w, min)| w - min).sum();
        for (w, min) in w.iter_mut().zip(MIN_WIDTHS) {
            *w = (*w - short * (*w - min) / slack).round();
        }
        // Rounding may leave the sum off by a pixel: the last pane absorbs it.
        w[2] = available - w[0] - w[1];
    }
    set_widths(panes, total, w);
}

/// How the room is shared when the Main screen **opens**: the tree, the middle
/// pane and the inspector, as 3 : 4 : 3 (RFC 115 §S2b step 4, review 111). The
/// grid used to open 50 / 25 / 25, so the file tree, which needs the least,
/// got the most. The middle pane holds two columns side by side and opens
/// widest; the tree and the inspector open equal.
///
/// **They are held to the minimums, not the other way round:**
/// `the_panes_open_in_the_shares_and_never_under_a_minimum` fails if these shares
/// give a pane less than its minimum at the smallest window, and
/// `tab_visits_every_control_once_in_reading_order` (the matrix, at that window)
/// fails if the tree opens too narrow for a long file name to be seen whole.
/// Since the tree's minimum itself keeps that name whole (`TREE_MIN_W`), the
/// opening can no longer depend on the margin: at the smallest window the tree
/// opens at 260 against a minimum of 250, and nothing below the minimum can
/// be reached by opening, dragging or shrinking.
pub(crate) const OPENING_SHARES: [f32; 3] = [3.0, 4.0, 3.0];

/// The panes' widths when the Main screen opens in a grid `total` wide: the room
/// left after the gaps, shared by [`OPENING_SHARES`]. A grid with no room beyond
/// the minimums gets the minimums.
pub(crate) fn opening_widths(total: f32) -> [f32; 3] {
    let available = total - 2.0 * PANE_SPACING;
    if available <= MIN_WIDTHS.iter().sum::<f32>() {
        return MIN_WIDTHS;
    }
    let share: f32 = OPENING_SHARES.iter().sum();
    let tree = (available * OPENING_SHARES[0] / share).round();
    let diff = (available * OPENING_SHARES[1] / share).round();
    [tree, diff, available - tree - diff]
}

/// Lay a fresh grid out at its opening widths, in a grid `total` wide.
pub(crate) fn open(panes: &mut State<PaneKind>, total: f32) {
    set_widths(panes, total, opening_widths(total));
    fit(panes, total);
}

/// What a divider drag asks for, held to what the panes allow: the ratio to
/// apply for `split` when the reader drags it to `ratio`.
pub(crate) fn clamp_drag(panes: &State<PaneKind>, total: f32, split: Split, ratio: f32) -> f32 {
    let Some((outer, _)) = dividers(panes) else {
        return ratio;
    };
    let Some(current) = widths(panes, total) else {
        return ratio;
    };
    let available = total - 2.0 * PANE_SPACING;
    if split == outer {
        let lo = TREE_MIN_W;
        let hi = (available - DIFF_MIN_W - INSPECTOR_MIN_W).max(lo);
        let tree = (total * ratio - PANE_SPACING / 2.0).round().clamp(lo, hi);
        (tree + PANE_SPACING / 2.0) / total
    } else {
        let rest = total - current[0] - PANE_SPACING;
        let lo = DIFF_MIN_W;
        let hi = (rest - PANE_SPACING - INSPECTOR_MIN_W).max(lo);
        let diff = (rest * ratio - PANE_SPACING / 2.0).round().clamp(lo, hi);
        (diff + PANE_SPACING / 2.0) / rest
    }
}

/// A divider drag, applied: held to the minimums, then the rest of the grid
/// fitted again (moving the outer divider rescales the two panes beside it).
pub(crate) fn drag(panes: &mut State<PaneKind>, total: f32, e: pane_grid::ResizeEvent) {
    let ratio = clamp_drag(panes, total, e.split, e.ratio);
    panes.resize(e.split, ratio);
    fit(panes, total);
}

# RFC 115 §S2b, main slice — empty the known-debt lists

**For.** dev team · **From.** architect · **Date.** 2026-12-16
**Design.** `rfcs/accepted/115-elderly-reader-accessibility.md` §S2b, items A–I
(F is done). This handoff adds **one design decision, for E** (§E below), made
under the owner's delegation of 2026-12-16.
**Starts.** Now. RFC 110 is implemented, and nothing else is ahead of it.

## What "done" means

All three lists are empty and their checks assert the plain rule:

| List | Where | Today |
|---|---|---|
| Layout known-debt | `crates/aaai-gui/src/layout_check/known_debt.txt` | 152 lines: E (the 800 × 550 Main screen and its three dialog scenes), one Japanese line at 1280 × 720, and A's 8 |
| Hidden Tab stops | `HIDDEN_STOPS`, `crates/aaai-gui/src/layout_check/tests/keyboard.rs` | `opening-recent-long-path, 1` (A) |
| Target size | `KNOWN_DEBT`, `crates/aaai-gui/src/target_size_check/tests.rs` | 12 controls under 44 px |

Also done: G has its own check, D's check exists, and I's text comes from the
locale files. **No list may grow**, except where step 1 says so.

## Order: one commit per step, red first wherever a test is new

### Step 1 — the harness first (tests only)

1. **H's scene:** add `Opening` **with both folders chosen** to the matrix, in
   every language, size and theme, like the others. Its findings go onto
   `known_debt.txt`. **This is the one growth allowed**, and the commit says how
   many lines it added.
2. **D's check (level 2), red now:** with an error toast standing, **no
   interactive control and no status label lies under the toast stack**. Assert
   it on every Main cell. Use the probe's bounds; compare rectangles, not
   pictures.
3. **I's test (level 2), red now:** for each strategy, in `ja`, the inspector's
   explanation is the `ja.yaml` text. One Japanese cell per strategy is enough;
   English is the baseline.
4. **G's check (level 2):** every file-tree row's status-mark column has the
   **same fixed width**, a named constant, in every cell. That holds whatever
   font the user has, and is why G needs no font in the test. Red now if the
   column is not fixed; if it already is, say so.

### Step 2 — I: the locale files are the only source of UI words

Per RFC 115 §S2b I. Add `strategy_<kind>_desc` beside each `strategy_<kind>` in
`crates/aaai-gui/locales/en.yaml` and `ja.yaml`, chosen in the **same
exhaustive `match`** the names use. Delete `AuditStrategy::description()` from
`crates/aaai/src/config/definition.rs`; its only caller is
`views/inspector.rs`. Write the Japanese in the voice of the existing
`strategy_*` names: short and plain, no jargon. CHANGELOG: the explanations
are now Japanese in the Japanese UI, and the library lost `description()`.

### Step 3 — A and H: rows on the Opening screen

A (the recent project's *Open* and `×`) and H (*Change folder* /
`フォルダを変更`) are the same squeeze F was: the text keeps its natural width
and takes the row. **Take F's fix**: the text fills and wraps, and the buttons
keep their own width. `HIDDEN_STOPS` becomes empty; **delete the constant and
its entry**, and keep the assertion, now with no exception.

**→ Checkpoint: commit locally and send steps 1–3 for review.**

### Step 4 — B, C and the 44 px targets

- **B:** `.text_size(11)` and `.text_size(13)` move to typography roles. Extend
  RFC 099's V1 grep to `.text_size(`, so the next literal fails CI.
- **The 12 controls:** text inputs (36.8 px), pick lists (34.9 px), and the two
  at 26.9 px (the search bar, and the second control in the Settings dialog).
  Each reaches 44 px **through a token**, not a literal: the padding comes
  from `design_tokens`, so §S3's text scale will carry it later. Remove each
  `KNOWN_DEBT` entry as its control passes. **When the list is empty, delete
  it**, and make `every_control_reaches_44px` assert the plain rule with no
  list at all (RFC 115 §S2b, *Done when*).
- **C:** the `// ABDD ≥44px` comment on `bottombar.approve_and_save` goes once
  that control passes.

### Step 5 — D: a standing error is part of the layout, not an overlay

**Revised 2026-12-16 after the measurements in review request 109.** All six
toast positions cover controls or status at both sizes, so the position cannot
be the fix. **A message that stays until the reader acts must not be an
overlay.** Design:

- **Errors become notices.** `App` holds the standing errors as plain state
  (one `Vec`, newest first). Each one renders as snora's `Notice`
  (`snora::design::notice::Notice`, through the `snora` facade; do not depend
  on `snora-widgets` directly), `Tone::Danger`, with its title, message and
  hint, and a dismiss `×`.
- **Where:** one region at the top of the body, **on every screen**, above the
  screen's own content. It moves the content down and covers nothing. It is
  empty, and takes no space, when nothing stands. Several errors stack in it,
  newest on top, each dismissed on its own: an earlier error is never lost to
  a later one.
- **An error toast cannot be built.** `push_toast` takes an intent type with
  no error variant (`Info`, `Success`, `Warning`), and errors go through one
  `push_error(...)` that adds a notice. All seven `ToastIntent::Error` sites
  move to it (`app/update/audit.rs`, `save.rs`, `dialogs.rs`). The compiler,
  not a test, guarantees no error toast.
- **Focus:** an error appearing does **not** move focus. The reader's place
  stays where it was. The notice's `×` is a Tab stop. On dismiss, snora moves
  focus to the nearest control (its RFC-120): assert that in a test, do not
  build our own.
- **Toasts keep `BottomEnd`.** They now carry only messages that go by
  themselves. Of the positions measured, the bottom-end corner covers the
  footer's *Help* and *Settings*: the controls a reader is least likely to
  need in the seconds after an action. `TopEnd` would cover *Undo*, which is
  exactly what a reader reaches for after an *approved* toast.

**Tests, replacing step 1's D check, not loosening it:**

| Level | Assertion |
|---|---|
| 1 | for the re-run failure and a save failure, the error ends as a notice, and the toast list is empty |
| 1 | dismissing one of two notices removes that one only |
| 2 | a new scene, *Main with two standing errors* (Japanese the longest), in every language, size and theme: the matrix's existing assertions hold, and no notice overlaps any other element |
| 2 | Tab reaches each notice's `×`; after dismissing the focused one, a control has focus |

Rename step 1's red test to the design it now checks. Its rectangle comparison
stays, applied to the notice region. CHANGELOG: errors now appear in a bar at
the top and stay until closed, instead of in a corner over the controls.

### Step 6 — G: a mark column no font can starve

Give the status marks a fixed-width column, its width a named constant sized
for the widest mark in the bundled faces, plus a margin for a wider system
face. Step 1's G check goes green. The second case on record (`All set` /
`完了` in the middle pane) is E's: step 7 settles it.

### Step 7 — E: the smallest window is a size the app works at

**The decision.** The window gets an **enforced minimum size**, and **the
matrix's smallest cell is that minimum**: one constant, read by
`window::Settings::min_size` in `crates/aaai-gui/src/main.rs` and by the matrix.
The minimum is **derived, not guessed**:

- each of the three panes has a minimum width, named in one place: the width
  at which its content shows every label in full, in every language;
- the window's minimum width is the panes' minimums, plus the grid's spacing;
  its minimum height is what the toolbar, the bottom bar and a usable pane
  need;
- dragging a divider cannot squeeze a pane below its minimum. `PaneGrid` has
  `min_size`; if one value cannot serve three panes, clamp in `pane_resized`.

**Why this and not an adaptive layout.** At 300 px the Main screen is
unusable (RFC 115 §S2b E). Folding panes into one another at small sizes adds
modes that a reader must understand, and the matrix must cover. A minimum
window is one rule that a reader never sees fail. §S3's larger text will raise
the minimum; the minimum then scales with the text size, as §S3 decides. Build
the constant so that it can.

**If the derived minimum is above 800 × 550,** it replaces 800 × 550 in the
matrix, and RFC 099 T8's "800 × 550 usable" is superseded: say so in the
request. Every Main line on `known_debt.txt` must be gone, including the one
Japanese line at 1280 × 720 (`左パネルからファイルを選択してください。`).

**The error region is bounded here too (added 2026-12-16, review 110).** Its
height is unbounded today, so enough errors starve the panes at any size. Give
the region at most what is left once the panes keep their **derived minimum
height**: window height − toolbar − bottom bar − that minimum. Beyond that it
scrolls inside itself. One constant chain, no percentage. Then
`Scene::measured_at` goes: the two-errors scene is measured at the minimum
window like every other scene. Test: with five standing errors at the minimum
window, the panes keep their minimum height and the matrix is clean.

CHANGELOG: the window has a minimum size; toasts' position, if step 5 moved
them; controls 44 px high.

## Tests: what they check, and where

The design is the source of the tests, not the code. Level 1 is logic, level 2
the headless matrix, level 3 a real window.

| Item | Level | Assertion |
|---|---|---|
| H | 2 | the new scene is in the matrix; no debt lines from it at the end |
| I | 2 | each strategy's explanation in `ja` is the `ja.yaml` text |
| A, H | 2 | `HIDDEN_STOPS` gone; the Tab-reach assertion has no exceptions |
| B | CI grep | no `.text_size(` literal in `crates/aaai-gui/src/` |
| 44 px | 2 | `every_control_reaches_44px` with no list |
| D | 2 | no control or status under a standing toast stack, every Main cell |
| G | 2 | the mark column has the fixed width in every cell |
| E | 1 + 2 | the minimum is the derived constant, and the matrix's smallest cell is that constant and is clean; a divider drag below a pane's minimum is clamped |

## Level 3: the worst case and a baseline, nothing more

`gui-session.sh`, scratch state, one instance. The answer to each question is
the capture:

1. Opening with both folders chosen, Japanese, smallest window (H).
2. Main with an error toast standing, Japanese, smallest window (D).
3. Main at the minimum window, Japanese, with an entry selected (E, and G's
   second case).
4. The same as 3 at 1280 × 720, English: the baseline.
5. **Carried:** Settings opened from the keyboard, focus on the theme
   drop-down (review 107), and the rule editor at the smallest window in
   Japanese (review 103).
6. **New:** try to shrink the window below the minimum; capture that it stops.
   Use the compositor's own resize on the scratch instance, never on another
   window.

## Local resource rules

Heavy passes run through `.git-exclude/tools/heat-guard.sh`, and each request
quotes its `cost:` line. Locally, run only the crates a step touches
(`aaai-gui`; `aaai` too in step 2); CI runs the rest. **No whole-suite strace
is required**: no step touches state-writing code or the write backstop. If a
step does, run it under the guard.

## Commit locally and send for review. Do not push.

Two requests: after step 3, and after step 7.

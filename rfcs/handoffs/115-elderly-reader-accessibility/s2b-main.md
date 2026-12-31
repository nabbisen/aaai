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

**Also in this step (review 111):** the panes' **opening** widths. Today they
open at 50 / 25 / 25, so the file tree, which needs the least width, gets the
most. Propose opening widths derived from `app/panes.rs`'s minimums, measured
at 1280 × 720 in both languages, and say what each pane gains. One constant
set, beside the minimums.

- **B:** `.text_size(11)` and `.text_size(13)` move to typography roles. Extend
  RFC 099's V1 grep to `.text_size(`, so the next literal fails CI.
- **The 12 controls:** text inputs (36.8 px), pick lists (34.9 px), and the two
  at 26.9 px (the search bar, and the second control in the Settings dialog).
  Each reaches 44 px **through a token**, not a literal: the padding comes
  from `design_tokens`, so §S3's text scale will carry it later.
  **Revised 2026-12-22 for snora 0.74: every single-line text field becomes
  `snora::design::text_input(tokens, value, direction)`.** Its vertical
  padding is at least what `targets.min` needs (`form/text_input.rs`, the
  padding block), and that token is already ours at 44. So the height comes
  from the one token, with no padding of ours. It also fixes what iced's field
  draws today: an edge of 1.5–1.65:1, a hint of 1.0–1.1:1 and a disabled value
  of 1.0–1.35:1 (snora RFC-151 Unit 0), all under the contrast our V1 gate
  asks for. **Not moved:** the multi-line reason box (`text_editor`), which has
  no snora counterpart; measure it, and if it is under 44 px, pad it from a
  token. **Watch for a field with no `on_input`:** snora's is inert (no Tab
  stop, no selection, no copy), where iced's could be selected and copied. A
  value a reader copies but cannot change becomes `text`, as snora's guide
  says. The pick lists: measure them after the move; if snora's `select`
  serves them, take it, as RFC 106 Unit C did for the strategy picker. Remove each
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

### Step 6b — take snora 0.76 before step 7 (added 2026-12-22; retargeted 2026-12-24)

**Take 0.76, not 0.74.** 0.76 fixes a fault in 0.75 and earlier: a control
that did not fit was invisible but still a Tab stop, and Enter pressed it.
Letter:
`.git-exclude/upstream/snora/receive/0.76.0/snora-0.76.0-to-app-teams-controls-that-did-not-fit.md`;
guides: snora's *migration 0.74 → 0.75* and *0.75 → 0.76*. Everything below
about 0.74 still holds; the 0.75 and 0.76 items follow it.

snora 0.74 makes **every control with words 44 px wider, in every state**,
because a disabled one now carries a slash in a reserved space. Step 7 derives
the minimum window from content widths, so it must measure the new widths, not
the old. Letter:
`.git-exclude/upstream/snora/receive/0.74.0/snora-0.74.0-to-app-teams-release-news.md`;
guide: snora's *migration 0.73 → 0.74*.

- `snora = "0.74"`, `cargo update -p snora`: **only snora's crates move.** Say
  so, or say what else moved and why.
- **The compile change:** `design::control` and `snora::control` take the
  writing direction as their last argument. There are 35 call sites. **Do not
  write `LayoutDirection::Ltr` 35 times:** give `App` one place that answers
  the direction, and pass that. The error region's `Notice` already hard-codes
  `Ltr`; make it read the same place.
- **0.73 also arrives:** its removals (`Holds`, the toast subscription,
  `on_toast_attention`) are already gone from our code since snora 0.72. Its
  redraw of disabled controls is part of what you measure.
- **The layout lists will move.** Wider buttons may clip the toolbar or squeeze
  the panes at 800 × 550. **The known-debt list may change in this one commit,
  and only by what the bump causes.** List the lines added and removed in the
  commit message. Step 7 must then remove every line this commit adds. The
  target-size and Tab checks must stay green with no new exception.
- The two sentences snora asks us to re-check ("is never clipped", "no IPC"):
  **we quote neither** (checked 2026-12-22). Nothing to do.

**From 0.75:**

- **The focus ring is `palette.focus`; `focus.ring_color` is no longer drawn**
  and is deprecated. Our V1 test reads `focus.ring_color`
  (`crates/aaai-gui/src/contrast_check/tests.rs`, three sites), so **today it
  asserts a colour that never reaches the screen.** Assert `palette.focus`
  instead. snora's `Palette::check` now holds it to **4.5:1**, and a colour
  that fails it is replaced by black or white. So assert ≥ 4.5:1 for every
  preset: that is how we know the colour we chose is the one drawn. If a preset
  fails, fix its token; do not lower the bar.
- **A control that becomes disabled loses focus, to nothing.** Where pressing
  a control disables it (for example *Save* once nothing is left to save), the
  reader's place is lost. `pressing_a_control_keeps_focus_on_it` should find
  every case. **Rule: focus never goes to nothing.** Name a target and focus
  it from the `update` that disables the control, as snora's guide shows. For
  each case, **propose the target in the request, and I decide**: the right
  next place differs by control.
- **A pressed control draws a ring while pressed.** No test of ours compares
  pixels, so nothing to regenerate. Say so if that turns out wrong.

**From 0.76:**

- **Dialogs scroll what does not fit.** Settings computes its own scroll
  budget from `App::window_size` (RFC 110). If snora's scrolling gives the same
  result, **delete ours**: one mechanism, snora's. Settings' scenes and
  T1–T12 must stay green. Keep `App::window_size` itself, because step 7
  needs it for the error region's bound.
- **A control under 1 px is no longer a Tab stop and cannot be pressed.** Our
  matrix already reports such a control as *collapsed*. A debug build also
  logs each one; quote any such line you see.
- **Notices move their buttons below the text when the text would break**, so
  the error region's heights change. The matrix measures them; nothing to
  design.
- **A row of our own with more controls than fit is not wrapped by snora.**
  The toolbar is that row. **Step 7's minimum keeps it on one line**: the
  minimum width includes the toolbar at full width. Do not make it wrap. A
  toolbar whose buttons move between lines with the window size is harder to
  learn than a window that will not shrink further.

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

### Step 6c — take snora 0.77 before step 4 (added 2026-12-27)

**`render` now answers Tab and Shift+Tab itself.** Letter:
`.git-exclude/upstream/snora/receive/0.77.0/snora-0.77.0-to-app-teams-tab-works-by-itself.md`;
guide: snora's *migration 0.76 → 0.77*. It goes before step 4, because step 4
adds snora text inputs, which are new Tab stops.

- **We wired Tab ourselves, and must stop in this same commit**, or one press
  moves focus twice: the Tab arms of `page_key_message`
  (`app/subscription.rs`, under a dialog and on the page),
  `Message::Traverse`, and its handler's call of `snora::keyboard::traverse`
  (`app/update.rs`). `traverse` is deprecated and goes in 0.80. Under a dialog,
  the key table then answers nothing at all. Keep its function and T6 as they
  are, with Tab removed from the allowed keys. F6 for the panes is ours and
  stays.
- **We draw no layer of our own over `render`** (RFC 110 removed the last
  `stack!`), so `answer_tab` is not needed. Say so if you find one.
- **The proof is the existing keyboard matrix.** Every Tab test must stay green
  with our wiring gone. Add **one** test: a single Tab press moves focus
  exactly one stop.
- **A toast no longer covers the focused control, and long toasts are no longer
  cut.** Nothing to do; D's design stands.
- Only snora's crates move; say which.

### Step 6d — zbus, snora 0.78 and the tree's minimum, before the session (added 2026-12-31)

Three commits, in this order, then **one** request. The level-3 session waits
for them, because 0.78 changes how selects close and where Tab goes at the
end, which is what step 8 presses.

1. **`cargo update -p zbus`: security, first, `Cargo.lock` only.**
   RUSTSEC-2026-0724 and -0740 (zbus 5.16.0) and -0741 (zvariant 5.12.0):
   one D-Bus message can cut the program off from D-Bus, use up its memory or
   panic it. They reach us through iced's `linux-theme-detection`, which RFC
   116 kept on purpose. The update moves zbus to 5.19.2 and zvariant to 5.15.2,
   and fixes all three; it also **adds two crates, `syn` 3 and `zcheapstr`**.
   A new crate in this path needs a look: for each, give its publisher, its
   repository and its licence, and run `cargo deny --locked check -D warnings
   licenses sources` and `cargo audit` (the three must be gone; the allowed
   warnings may shrink, never grow). **`main` is not red yet only because CI
   has not run since the advisories appeared; the next push would turn it
   red.** So this commit goes on top of nothing else of yours, and I push the
   batch together.
2. **snora 0.78.** Letter:
   `.git-exclude/upstream/snora/receive/0.78.0/snora-0.78.0-to-app-teams-one-match-arm-and-zbus.md`;
   guide: *migration 0.77 → 0.78*.
   - **We use no header menu** (checked: no `MenuAction` in `crates/aaai-gui/src/`),
     so the new match arm does not apply. Say so if the compiler disagrees.
   - **A select now closes on a click outside and on Escape by itself.** We
     close selects ourselves (`closes_a_select` in `app/update.rs`, and what
     calls it). **If snora's does the same, delete ours**, as for Tab in step
     6c: one mechanism. The select tests (T11 and the keyboard matrix) must
     stay green.
   - **Tab now goes round at the last control.** Our Tab tests count stops in
     reading order. If one now sees the wrap, the test changes to expect it;
     the behaviour is snora's and is right.
3. **`TREE_MIN_W` = 250** (review 112, decision 1), and **"focus on a row that
   is not whole on screen" becomes one of the findings** the per-pane minimum
   test counts, so that "the tree is clean 4 px below" can no longer be said.
   The minimum window does not change (the toolbar's 876 still decides).

Then rebuild the binary for the session and say "ready" again.

### The one level-3 session (added 2026-12-27)

The screen must be awake and unlocked, and the owner keeps it so **for one
session of about an hour**. Earlier attempts failed because it was not
(`focused-window` was `null`). So:

- **Hold every real-window check for this one session**, after steps 6c and 4
  are committed, so the captures show the finished UI.
- **Before asking for it, build the binary** (under the heat guard), so no
  build time falls inside the hour.
- **Ask for it in the request for steps 6c and 4**: "ready for the level-3
  session, about N minutes". The owner then names a time, and stays at the
  machine to keep it awake and unlocked.
- **In the hour, in this order:** step 8's presses (they decide what step 8
  fixes); the six carried captures; step 4's own (the text inputs, in Japanese,
  at the minimum window). If the hour runs out, stop and report what is left;
  do not stretch it.

### Step 8 — focus after removals and closes (added 2026-12-27, review 111)

**After a level-3 session, not from the headless harness.** For each case in
review request 111's table (`EditRule`, `RemoveLineRule`,
`SettingsIgnoreDirRemove`, `DeleteProfile`, the dialog closes, and
`SelectOpenChanged`), press it in a real window. **Fix only the cases where
focus really goes to nothing**, with the target that table proposes, which I
accept. For the dialog closes, focus returns to the opener (RFC 110 §0.5);
check whether T8 covers the press path the matrix uses. Each fix gets a
level-2 test that holds it.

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

Requests: after step 3 (done, 109); after step 5 (done, 110); steps 6b and 7
(done, 111); after steps 6c and 4 together; after step 8, the last. Earlier
plan, kept for the record: after steps 6b
and 7, **together**; after step 4, the last.

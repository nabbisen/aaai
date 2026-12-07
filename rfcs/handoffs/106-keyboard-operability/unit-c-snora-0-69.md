# RFC 106 Unit C — snora 0.69: close the two gaps snora closed for us

**RFC.** [`rfcs/accepted/106-keyboard-operability.md`](../../accepted/106-keyboard-operability.md),
status block, "Two named gaps wait on snora".
**Why now.** snora 0.69.0 is out
(`.git-exclude/upstream/snora/receive/0.69.0/snora-0.69.0-to-app-teams-release-news-2026-12-07.md`).
0.68 fixed the select's chevron; 0.69 scrolls focus into view (snora RFC-147).
**Order.** This unit, **then RFC 110.** RFC 110's tests are built on the
harness this unit repairs, and its render path is the one 0.69 changed.
**Evidence location.** `.git-exclude/evidence/106-keyboard-operability/unit-c/`

Standing rule: any run that may write state points `HOME` and
`XDG_CONFIG_HOME` (and `APPDATA` and `LOCALAPPDATA` on Windows) at a scratch
directory first.

## 1. What I measured (trial worktree of `8c80613`, 2026-12-07)

- `snora = "0.69"` and `cargo update -p snora` move **exactly the six snora
  crates**, from 0.67.0 to 0.69.0. **No code change is needed;**
  `clippy --workspace --all-targets -D warnings` is clean on 1.91.
- Tests: the `aaai` library, `aaai-cli` and the doc-tests all pass. **`aaai-gui`
  has 4 failures:**
  - **Three keyboard tests** (`pressing_a_control_keeps_focus_on_it`,
    `tab_visits_every_control_once_in_reading_order`,
    `tab_can_focus_a_file_tree_row_the_reader_cannot_see`) panic at
    `layout_check/tests/session.rs:154`:
    *"a task a test runs may only carry widget operations, got Action::Window"*.
    Cause: 0.69's focus tasks are an operation **followed by
    `window::Action::RedrawAll`** (`snora-0.69.0/src/keyboard.rs`, `then_redraw`).
    The scroll into view happens **at that redraw**, inside snora's `Inert`
    (`snora-interaction-0.69.0/src/into_view.rs`).
  - **`every_cell_matches_the_known_debt_and_nothing_else`:** 95 NEW
    findings, **all in the three dialog scenes**, all `collapsed`, all on page
    text behind the dialog (`Pending`, `Pending #2`, `Pending #3`, `src/main.rs`,
    `日本語のフォルダ/設定.yaml`, *Select a file…*). **Not explained.**
    `dump_one_cell` for `help-overlay/en/light/1280x720/default` prints those
    texts with **identical bounds and visible bounds** on 0.67 and 0.69. So the
    new findings do not come from the text geometry the dump shows. They come
    from something else `check_cell` looks at.

If your run differs, that is a finding.

## 2. The slices, each its own commit

### C0. The bump alone

`Cargo.toml` and `Cargo.lock`, and nothing else in the commit. The four failures
above are expected, so this commit does not pass the suite by itself. **Do not
push it alone; Unit C pushes whole.**

### C1. The harness runs a redraw as the runtime does

`Session::run_known_task` must accept `Action::Window(RedrawAll)` and treat it
as **a redraw**, the work the real runtime does, so that 0.69's into-view
scroll happens in the test as it does in a window. **Do not drop it
silently.** Silently, the harness would stop seeing the behaviour this unit
exists to adopt. Any other action still panics, as now.

**Proof that it is a real redraw:** after C1, a Tab onto a file-tree row below
the fold leaves that row inside its scrollable's viewport.

### C2. Explain the 95, then act

**Before touching `known_debt.txt`, find what produces the 95 findings and
write it down.** Candidates I could not rule out:

- a probe field other than text bounds;
- snora 0.68's ring offset (2 px off every control) meeting a dialog's clip;
- the probe seeing the page under our hand-rolled `stack!` differently once
  snora wraps the skeleton.

Then:

- **A harness fidelity change** (the layout is unchanged and the probe reads it
  differently): fix the probe, not the list.
- **A real layout change** in the page behind a dialog: report it to me with
  the cause, and wait. Do not add lines; the list only shrinks.

### C3. Hidden stops close

With C1 in, Tab into a scrolled area should bring the control into view in the
**Main and Opening scenes**, where controls sit inside snora's `render`.
`HIDDEN_STOPS` falls to measured values, and **zero is the expectation** for
those scenes. `tab_can_focus_a_file_tree_row_the_reader_cannot_see` inverts. It
becomes the test that Tab onto a hidden row scrolls it into view, under a
name that says so.

**The three dialog scenes may keep hidden stops.** Our dialogs are stacked
outside `render`, so no `Inert` wraps them. RFC 110 moves them inside, and
their stops go to zero there. Record each count as it is.

### C4. The strategy picker becomes a `design::select`

`views/inspector.rs`, `strategy_pick` (`:312`), the last `pick_list` in the
inspector. It follows B2's pattern: a `SelectId`, `.opened`, `.on_open_change`,
and closing on choose. Add the three scenes review request 099 finding 8 found
unrendered (the template, LineMatch-action and Regex-target selects), so all
four selects are measured. **The layout debt list must not grow.** If the
chevron still collapses anywhere, that is a report to snora, not a list line.
The CHANGELOG line that the strategy drop-down "still needs the mouse" goes.

### C5. Docs

CHANGELOG: one entry. The strategy picker now works from the keyboard, and Tab
scrolls the focused control into view. Remove "Tab can land on a row that is
scrolled out of view" from the Unit B gap note, leaving the dialog gap (RFC 110).

## 3. Out of scope, recorded so nobody adopts them by accident

- **The soft presets and `Appearance { scheme, contrast }`** (0.69). They are a
  reader-choice feature, and they belong with RFC 115 §S3's text-size
  preference. They are not part of a bump.
- **0.70's two breaking changes** (snora RFC-148: toast countdowns; RFC-149:
  builder types). Each gets its own bump. For RFC-148, note now:
  `App::toast_holds`, the `Holds::sweep` call in `app/update/dialogs.rs:192`,
  and `rfc116_error_toasts_stay_and_others_expire_through_holds_sweep` all
  become dead.
- **HC screenshots without shadows:** our three dialogs paint their own shadow
  until RFC 110 deletes it (§4.0b), so nothing changes for us here.

## 4. Acceptance

1. Whole suite green on `+1.91 --locked`; fmt and clippy clean.
2. C1's proof, and C2's written explanation with what you did about it.
3. `HIDDEN_STOPS` lower, every count measured, and the Main and Opening scenes
   at zero, or each non-zero explained.
4. Four selects measured, the debt list not grown, and the keyboard check
   covering the strategy select.
5. The standing whole-suite `strace`: no write outside `/tmp`.
6. One level-3 capture: Tab down the file tree past the fold, with the ring
   visible on a row that scrolled into view.

## 5. Commit locally and send it for review. Do not push.

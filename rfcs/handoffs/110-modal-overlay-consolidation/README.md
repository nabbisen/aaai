# RFC 110 handoff — dialogs into snora's layout

**RFC.** [`rfcs/accepted/110-modal-overlay-consolidation.md`](../../accepted/110-modal-overlay-consolidation.md)
— read **§0 first** (the 0.67 refresh, which overrides the body where they
disagree), then §4, §4.0b, §4.1 and §6. This handoff sequences that work; it
does not restate it.
**Status.** Accepted 2026-08-21; refreshed 2026-12-02. **Release-blocking**
(RISK-009).
**Evidence location.** `.git-exclude/evidence/110-modal-overlay-consolidation/`

## 0. When to start

After RFC 106 Unit B is on `main`, §B0c of
`rfcs/handoffs/106-keyboard-operability/README.md` (the write backstop) is
approved, **and RFC 106 Unit C (snora 0.69,
`rfcs/handoffs/106-keyboard-operability/unit-c-snora-0-69.md`) is on `main`**,
and so is **the snora 0.72 bump** (`.git-exclude/reviewed/104-snora-0-72-bump-2026-12-15.md`,
added 2026-12-15).
Unit C repairs the harness this RFC's tests run on. Re-check this handoff's
snora line references against 0.69 before starting. This RFC's tests press dialog buttons that save. Settings' *Save*
is one.

Standing rule from 099: any run that may write state points `HOME` and
`XDG_CONFIG_HOME` (and `APPDATA` and `LOCALAPPDATA` on Windows) at a scratch
directory first.

## 1. Tests first — write each one red, then make it green

Record the red output of each in the evidence folder before changing `view()`.

| # | Test | Red today because |
|---|---|---|
| T1 | §6 item 8: `snora-modal-dim` is present once each dialog is open | we paint our own backdrop |
| T2 | §6 item 4 (D1): guard, reveal *discard*, Escape, reopen: *discard* is hidden | RFC 110 §2.3 |
| T3 | §6 item 5 (D2): Settings, change theme, Escape: theme is back to the pre-open value | RFC 110 §2.3 |
| T4 | §0.9 row 10: Tab under each dialog visits only its controls | page-behind stops, 1,152 |
| T5 | §0.9 row 11: no page message from a press under a dialog | `SaveDefinition` and `RerunAudit` arrive |
| T6 | §0.9 row 12: each page shortcut, with each dialog open, publishes nothing | the subscription is global |
| T7 | §0.9 row 13: Escape with a dialog open changes only that | `EscapeKey` may also deselect |
| T8 | §0.9 row 14: focus back on the opener after close | nothing restores it |
| T9 | §6 item 6: Escape and outside-click leave identical state, per dialog | two paths today |

**T6 must exercise the key table itself**, not only the messages it produces.
099 finding 8 found the harness runs no key table. Factor the
key-to-message mapping out of the subscription closure into a plain function of
`(key, modifiers, any_modal_open)`, so a test can call it. The subscription then
only forwards. Keep the function's name and signature obvious.

## 2. The change, in order

1. **Renderer.** `snora::render(layout)` → `snora::design::render(layout,
   &self.design_tokens)` (§0.1). Build, run the suite, and note what moves,
   toasts included, before going on.
2. **Dialogs into the layout.** One `modal_content()` accessor decides which
   dialog, if any, goes to `layout.dialog(Dialog::new(…))` (§4, §4.1). Delete the
   three `stack![base, backdrop, dialog]` blocks in `app/view.rs` **and** the
   three `dialog_style()` functions (§4.0b).
3. **One dismissal path.** `CloseModals` delegates to `CloseSettings`,
   `CloseHelp` and `NavGuardCancel`. Delete `EscapeKey`'s modal arms (§4.1,
   §0.4).
4. **Silence the page's shortcuts under a dialog** (§0.3): the key table
   function returns only Tab and Shift+Tab when `any_modal_open`.
5. **Focus return** (§0.5): give the three openers named ids, and return the
   focus task from each close handler.
6. **Harness.** In `layout_check/tests/keyboard.rs`, delete the dialog-scene
   exclusion (`skip`, `page_controls`) and make the zero page-behind count an
   assertion. `HIDDEN_STOPS` for the three dialog scenes will move; it is a
   ratchet that only goes down, and the moves are reported.
7. **Docs.** CHANGELOG: replace the Unit B gap note about the page behind a
   dialog. The keyboard help overlay's text may now say that Tab stays inside a
   dialog. RFC 106 §5b's ban was on claiming containment we did not have.

## 3. Do not

- Depend on `snora-interaction`, or build a focus trap of our own (§0.2).
- Keep a local backdrop or card "for now" (§7, first row).
- Fix anything §3 of the RFC puts out of scope, the batch sheet included.

## 4. Report

- The red-then-green logs for T1–T9.
- The level-3 captures §6 item 3 asks for: one per dialog per preset (12),
  plus one with a toast showing, for the renderer change.
- §6 item 3a, pointer containment, checked **before and after** as the RFC
  says.
- What, if anything, changed for the selects inside Settings: snora's
  `render` answers ↓ ↑ Home End in an open menu (`snora-0.67.0/src/render.rs`,
  `MenuKeys`). Report it; do not build it.
- Test-count delta as measured.
- The final whole-suite `strace` with the standing filter: no write outside
  `/tmp`.

## 5. Commit locally and send it for review. Do not push.

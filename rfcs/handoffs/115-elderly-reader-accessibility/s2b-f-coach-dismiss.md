# RFC 115 §S2b item F — the coach line's dismiss button gets its label back

**RFC.** [`rfcs/accepted/115-elderly-reader-accessibility.md`](../../accepted/115-elderly-reader-accessibility.md) §S2b, item F
**Authorized.** By the owner, 2026-11-30, with E and G. **F goes first.**
**Start after** RFC 106 Unit A is on `main` and green, with its regenerated
known-debt list (review 094). **Before** RFC 106 Unit B.
**Evidence location.** `.git-exclude/evidence/115-elderly-reader-accessibility/`

## The defect

The first-run coach line explains what the file tree is, once per session, with
a button that dismisses it: `Got it` / `了解`. RFC 106 Unit A's headless layout
check shows that button **laid out with no width**:

- **at the default 1280 × 720 in Japanese** — a Japanese user's first screen
  shows a dismiss button with no label;
- at 800 × 550 in English and in Japanese.

It is on the layout check's known-debt list, in the Main scenes and repeated
under the dialogs drawn over them. Re-read the list after Unit A's
regeneration; the exact lines may have moved.

## The cause

`crates/aaai-gui/src/views/main_view.rs`, the `coach_line` block (RFC 077). The
row is

```
row![ coach text, space().width(Length::Fill), dismiss button ]
```

and the text keeps its natural width. When the sentence is long, as
`main.coach_line` is in Japanese, the text takes the whole row and the button
gets what is left: nothing.

## What to change

**The text yields; the button never does.** The obvious shape is to let the text
take the remaining width and wrap within it, and to drop the `Fill` spacer the
text now makes redundant, so that the button keeps its own natural width at
every window size and language. The exact layout is yours. The requirement is
that **no length of coach text can take width from the button**, in either
language and at either window size.

Not in this slice:

- **The button's height.** It measures 24.8 px and is on `target_size_check`'s
  known-debt list. RFC 106 Unit B rebuilds it as a `snora::design::control`,
  whose minimum target is 44 px. Do not hand-pad it here; the work would be
  undone a unit later.
- **The wording.** Neither string changes.

## Acceptance

| # | Condition |
|---|---|
| 1 | The layout check's known-debt list has **no** line for `Got it` or `了解`, and the check passes. The ratchet requires you to delete the lines that no longer fire, so their deletion is the proof |
| 2 | Nothing else on that list changes, and nothing new appears |
| 3 | A **level-2 test** holds it at the worst case: Japanese, 800 × 550, with the coach line shown, asserting the button's label is fully visible. It must fail before your change and pass after; show both |
| 4 | `target_size_check` is unchanged (the button's height is Unit B's) |
| 5 | fmt, clippy `-D warnings` and the full suite clean on `+1.91 --locked` |

## Evidence plan

| # | Question | Level | How |
|---|---|---|---|
| 1 | Does the button keep its width, in both languages and both sizes? | 2 | The layout check across its matrix; condition 1 |
| 2 | Is the fix held at the worst case? | 2 | Condition 3's test, red then green |
| 3 | Does the coach line still read well, now that its text wraps? | 3 | **One** capture through `.git-exclude/tools/gui-session.sh`: Main, Japanese, Light, coach line shown. Record the actual window size |

## When you are done

**Commit locally and send it for review. Do not push** until it is approved.
Explicit paths only.

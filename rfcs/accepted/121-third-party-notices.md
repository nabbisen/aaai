# RFC 121 — Third-Party Notices in Every Release Artifact

**Status.** **Accepted** 2027-01-02. The owner accepted it with both §8
decisions as recommended (*"Yes. Accepted. Verify carefully it matches my
fundamental philosophy."*). That verification is §10; it added N8, T9 and the
font hashes. Step 0 is done: the generator is our own (§7). Closes
**RISK-008** (release artifacts carry no third-party licence notices).
Release-blocking for `0.44.0` (`ROADMAP.md`, *Next cut*, step 2).

**Design owner.** high-capability model · **Decision owner.** nabbisen, project
owner · **Proposed implementer.** mid-capability model

**Builds on.** RFC 119 (which licences are acceptable; `deny.toml`). This RFC
is about meeting their terms: most of them require their notice to travel
with every copy, binaries included. RFC 120's `notices` job runs what this RFC
specifies.

---

## 1. Where we are (measured 2027-01-02, `main` = `93b1049`)

| Fact | Evidence |
|---|---|
| **The release archives carry the binary and nothing else.** Not even aaai's own `LICENSE` and `NOTICE`. RFC 119 §5 said they carried those two; they do not | `.github/workflows/release.yaml`, steps *Create release archives* |
| **Our three crates publish without `LICENSE` or `NOTICE`** | `cargo package --list -p aaai` (and `-p aaai-cli`, `-p aaai-gui`): neither file |
| **403 third-party crates are compiled into the two binaries**, over the three release targets together (normal dependencies only) | `cargo metadata --filter-platform <target>` per target, walked from `aaai-cli` and `aaai-gui` |
| **55 of them publish no licence file at all**: the iced crates, the snora crates, the objc2 family, and others | the same walk: no `LICENSE*`, `LICENCE*`, `COPYING*` in the package |
| **No shipped crate carries a `NOTICE` file** (Apache-2.0 §4(d)) | the same walk |
| **Fonts are built into the GUI binary, under licences no crate check sees** | below |

Fonts compiled into `aaai-gui`, found by reading the sources of the shipped
crates for `include_bytes!` of font files:

| Font | From | Targets | Licence |
|---|---|---|---|
| Fira Sans Regular | `iced_graphics` 0.14 (`fira-sans`, on by iced's defaults) | all | SIL OFL 1.1 ("or later"); "Digitized data copyright 2012-2016, The Mozilla Foundation and Telefonica S.A." |
| Iced-Icons | `iced_graphics` 0.14 | all | **none named**; "Copyright (C) 2020 by original authors @ fontello.com" (§4) |
| Cantarell Regular | `sctk-adwaita` 0.10 (`ab_glyph`, on through winit's Wayland decorations) | Linux | SIL OFL 1.1; Understanding Limited and Jakub Steiner, 2009–2011 |
| snora-marks | `snora-interaction` 0.78 | all | Apache-2.0; "Copyright snora authors" |

Licences and copyright lines are read from each font's own name table (ID 0,
copyright; ID 13, licence): review 114 for the first three, the architect for
snora-marks.

The crate declares MIT for `iced_graphics` and `sctk-adwaita`, so
`cargo-deny` sees MIT and is right to pass it: the fonts inside are a
different work. Other font files in the graph (`cosmic-text`'s, test and
example fonts) are not compiled in.

## 2. What every artifact carries

**Every release artifact carries three files beside the binaries, at the
archive root (DEC-008):**

| File | What | Source |
|---|---|---|
| `LICENSE` | aaai's Apache-2.0 | the repository's `LICENSE`, as is |
| `NOTICE` | aaai's notice | the repository's `NOTICE`, as is |
| `THIRD-PARTY-NOTICES.txt` | everything else we ship, and its terms | generated (§3) |

Artifacts: the three archives per Windows target and the two per Linux and
macOS target (today), the MSIX when RFC 120 revives it, and the Flatpak
(RFC 118), which installs the same three under
`/app/share/licenses/<app-id>/`. The published crates carry `LICENSE` and
`NOTICE` (§5); they ship source, not our dependencies, so they need no
third-party file.

`.txt` on the new file only, because a Windows user double-clicking an
extensionless file is asked what to open it with. `LICENSE` and `NOTICE` keep
the names every tool recognises.

**One notice file for all artifacts**: the union over both binaries and all
three targets. A Linux archive that also lists a Windows-only crate tells the
reader nothing false; a per-archive file would be five generations and five
chances to differ. Over-listing is harmless, under-listing is the breach.

## 3. `THIRD-PARTY-NOTICES.txt`

**Plain UTF-8 text, for a person to read.** In this order:

1. **A head**: "aaai `<version>` includes the third-party software below.
   Each part is used under the licence named for it. Where a part offers a
   choice of licences, every one offered is reproduced. The texts follow, each
   numbered; each line below names the numbers of its texts." Nothing else.
2. **Crates**: one line each, sorted by name then version:
   `name version — licence as declared — repository — texts 12, 40`.
3. **Fonts built into the GUI**: the same line for each font (§1's table), with
   its copyright line.
4. **Licence texts**: each distinct text **once**, numbered in order, followed
   by the crates and fonts that use it. A text that is a crate's own file
   carries its copyright line; after a standard text, each user's holders line
   (N3) is printed.

**Rules.**

| # | Rule |
|---|---|
| N1 | **Complete.** Every third-party crate that Cargo builds into either binary for any release target appears, by name and version (T1). Listing more is allowed; listing fewer is the breach |
| N2 | **No licence choice is computed.** The entry shows the crate's expression as declared. A crate with its own licence files is given those files, whatever they cover: they are what its authors ship, and nothing has to recognise which file is which licence. A crate with none is given the standard text of every licence its expression names that `deny.toml`'s `allow` holds. Over-inclusion is harmless and needs no SPDX parser. `deny.toml`'s `allow` stays the one source of the licence set (RFC 119) |
| N3 | **The crate's own files, verbatim.** Every licence file at the package root (a name starting `LICENSE`, `LICENCE`, `COPYING` or `NOTICE`, case ignored, and a root `LICENSES/` folder) is reproduced as is: it carries the crate's copyright line. When a package has none (50 today), the standard text of each licence N2 names is used, from `packaging/notices/licences/`, **without its placeholder copyright line**, and the entry says so and names the holders: the package's `authors` with e-mail addresses removed, else its `repository` |
| N4 | **`NOTICE` files** (Apache-2.0 §4(d)) are reproduced by N3's rule. None ships today |
| N5 | **Every font built in appears with its licence text and its copyright line**, as `fonts.toml` records them. They were read from the font's name table (ID 0, copyright; ID 13, licence) when the entry was written, and the entry pins the file's SHA-256 (§4), so the generator needs no font parser |
| N6 | **Offline and reproducible.** Generated from `Cargo.lock` and the fetched sources only, with no network after `cargo fetch`. The same commit gives the same bytes |
| N7 | **Not committed.** It is derived from `Cargo.lock` and one committed list (§4); a committed copy would be a second source to drift. It is generated in CI on every push (so a dependency bump that breaks it fails its own review, not the release) and again in the release build |
| N8 | **Third-party text is data, and checked before it is copied.** Every file and metadata string the generator copies must be UTF-8 (a leading BOM is dropped) and must hold no control character except tab and line feed (so no escape sequence reaches a reader's terminal), and no bidirectional override or isolate (U+202A–U+202E, U+2066–U+2069). Line endings are normalised to line feed. **Anything else fails the generator, naming the crate and file: nothing is silently altered or dropped.** A licence text we changed would no longer be the licensor's text; a person decides |

## 4. Fonts: one committed list, and a guard

**`packaging/notices/fonts.toml`** is the one place fonts are recorded. One entry
per font file found in a shipped crate's package:

- `crate`, `path`: which file.
- `shipped`: `true` if compiled in, with the target(s); `false` with the reason
  (`tests`, `examples`, or "not named by any `include_bytes!`").
- `sha256`: the file's hash. A font whose bytes change with a dependency bump
  fails the guard until someone re-reads it, even if its path is unchanged.
- For a shipped font: `licence` (SPDX id), `copyright` (read from the font), and
  the licence text's file beside it in `packaging/notices/`.

**The guard (a CI check, test-first):** every file with a font extension
(`.ttf`, `.otf`, `.ttc`, `.woff`, `.woff2`) in the package of any crate in §1's
walk must have an entry, keyed by crate name and path, whose hash matches. A dependency bump that brings a new font fails until
someone has looked at it. This is the check `cargo-deny` cannot make.

**Iced-Icons (decided 2027-01-02, review 114).** Its name table names no
licence, only "Copyright (C) 2020 by original authors @ fontello.com".
Fontello builds a font from icon sets that each have their own licence. Its
glyphs are `ok`, `down-dir`, `iced` and four private-use ones. `ok` and
`down-dir` are Font Awesome 4's names in fontello, and Font Awesome 4's font
is SIL OFL 1.1. **The notice lists it under iced's MIT ("Copyright 2019 Héctor
Ramón, Iced contributors") and under OFL 1.1**, with the font's own line and
this reading stated. Residual risk, recorded: the source of each glyph is
inferred, not proven.

**Residual risk, recorded:** an asset that is not a font (an image, a data
table under its own licence) is not guarded. None is known in the graph. The
guard covers fonts because that is where GUI graphs carry them.

## 5. Our own crates carry `LICENSE` and `NOTICE`

Each of `crates/aaai`, `crates/aaai-cli`, `crates/aaai-gui` gets `LICENSE` and
`NOTICE` as **symbolic links** to the root files, so the root stays the one
source. Cargo packages the link's target. CI checks that
`cargo package --list` names both files for each crate, and that the packaged
bytes equal the root's.

## 6. Tests and checks

Each is written first and seen to fail.

| # | Check | Fails when (mutation) |
|---|---|---|
| T1 | **The notice names every crate Cargo builds.** The oracle is Cargo's own resolver, not the generator's walk: `cargo tree -e normal --target <triple> -p aaai-cli -p aaai-gui`, per release target, the union. A crate in the oracle and not in the notice fails. A crate in the notice and not in the oracle is printed, not failed (§2) | one crate's entry deleted from the output |
| T2 | Every crate entry has at least one text. An entry without its own files has one standard text for every licence its expression names that `deny.toml` allows (N2) | one text removed |
| T3 | Every entry without a licence file in its package says so and names its holders, with no e-mail address; **no line of the output contains `<year>` or `<copyright holders>`** (N3) | the holders line removed from one; a placeholder left in one standard text |
| T4 | **The font guard** (§4) | a font file added to a fixture crate's package; one byte of a listed font changed |
| T5 | Every shipped font in `fonts.toml` appears in the notice file with its text (N5) | one font's entry removed |
| T6 | `packaging/notices/licences/` holds exactly one standard text for each id in `deny.toml`'s `allow`, and nothing else | a licence added to one side only |
| T7 | **Every archive holds exactly**: its binaries, `LICENSE`, `NOTICE`, `THIRD-PARTY-NOTICES.txt`, at the root. Checked in `release.yaml` before upload | the copy of `NOTICE` removed from one archive's step |
| T8 | Each of our crates' packages holds `LICENSE` and `NOTICE`, equal to the root's (§5) | one link removed |
| T9 | **Third-party text is checked (N8).** The generator fails, naming crate and file, on text that is not UTF-8, or that holds an escape or other control character, or a bidirectional override. It passes a BOM and CRLF, normalised | a fixture licence file with `ESC [2J`; one with U+202E; one in Latin-1 |

T1–T6 and T9 run in CI on every push, in one job (`notices`). T7 runs in the release
build; it is proved once on a branch by a dry run of the archive steps (no tag,
no upload). T8 runs with them.

## 7. How it is built

**Step 0, done 2027-01-02 (review 114): `cargo-about` measured, and not
taken.** It built on 1.91 (only with `--features cli`: a four-minute compile
on every CI run) and ran without the network. But, against Cargo's own graph:

- it **dropped 7 crates that ship** (optional dependencies its graph filters),
  and added 15 that no binary contains;
- for **84 crates it printed a standard text with the placeholder**
  `<year> <copyright holders>`, 34 of them although the package has a real
  licence file it did not recognise;
- `--fail` fails on none of this.

Repairing that means our own graph, our own file reading and our own copyright
lines around the tool: everything a generator does. **The generator is our
own**: `scripts/third-party-notices.py`, Python's standard library only, run
with `python3 -I`, beside `scripts/check-i18n-keys.py`. Python 3.11 or later,
for `tomllib`. Nothing to install and
nothing to trust beyond Cargo and Python. It:

1. walks `cargo metadata --locked --offline --filter-platform <triple>` for the
   three release targets, normal edges from `aaai-cli` and `aaai-gui`, and
   takes the union (403 crates today);
2. per crate, takes its root licence files verbatim, or the standard texts and
   holders line (N3);
3. adds the fonts from `packaging/notices/fonts.toml`;
4. prints each distinct text once, with its users; sorted, so the same commit
   gives the same bytes (N6).

Its checks (T1–T6, T8, T9) are Python `unittest` tests in `scripts/tests/`, run by
the `notices` job. Each mutation in §6 is a fixture case, so a check is seen to
fail before it is trusted.

Then, each step committed and sent for review:

1. The inputs and the checks, red: `packaging/notices/licences/` (the
   standard texts from SPDX's `license-list-data` at a pinned tag, recorded in
   a README there), `fonts.toml` with the OFL text, and T1–T6, T8 and T9.
2. The generator, and the `notices` job in `ci.yaml`: green.
3. The links (§5).
4. `release.yaml`: the three files into every archive, T7, and the branch dry
   run.
5. `docs/`: one paragraph in the installation pages, English and Japanese,
   on where the notices are. RFC 119 §5's wrong sentence is already corrected.
   `docs/src/threat-model.md`: one row for the new flow (§10).

## 8. Decisions for the owner — both accepted as recommended, 2027-01-02

| # | Decision | Recommendation |
|---|---|---|
| 1 | **Keep the two built-in fonts** (Fira Sans from iced, Cantarell on Linux from the window decorations) and carry their OFL notices, or switch iced's font feature off | **Keep them.** Carrying a notice is what the OFL asks and costs one entry each. Switching Fira Sans off changes the default font of every screen, which RFC 115's layout harness would then have to re-measure, for no gain to users. Cantarell draws the window title on Linux (Wayland); dropping it means reworking iced's default features, for the same lack of gain |
| 2 | **A short letter to snora** (drafted): ask that every snora crate publish its `LICENSE` | **Send it.** Today every app using snora ships six crates with no licence file, so each app has to guess snora's copyright line. The fix is theirs and small, and it helps every app team. We do not wait for it: N3 covers us meanwhile. (The font's licence needs no question: its name table says Apache-2.0, "Copyright snora authors") |

## 9. Out of scope

- An "Open-source licences" screen inside the GUI. The file beside the binary
  meets the terms; a screen is a feature, and can be proposed on its own.
- Source offers: no copyleft licence is in the graph (RFC 119), so none is
  needed.

## 10. Checked against the owner's philosophy (2027-01-02)

The owner asked for this check on acceptance. Each principle, what it
found, and what changed.

| Principle | Finding | Change |
|---|---|---|
| **Safe and secure** | The design copied third-party files into our artifacts verbatim, unchecked. A crate's `LICENSE` is text from outside our boundary (threat model B4), and a reader opens the notice with `cat` or an editor. An escape sequence or a bidirectional override in it would reach them. This is RFC 103's lesson (untrusted text reaching a reader), on a new surface | **N8 and T9.** The generator fails on such text and never silently edits it. `docs/src/threat-model.md` gets a row: *third-party text reaches a reader through the notice file*, B4 → reader, mitigated by N8, held by T9 |
| **Robust** | A font recorded by crate and path alone would stay "reviewed" if a bump changed its bytes, and so perhaps its licence | **`sha256` in `fonts.toml`**, and T4's second mutation |
| **Robust; tests validate the specification** | T2 as written asked which of a crate's files is which licence: the recognition step that made `cargo-about` unreliable | **N2 and T2 split by case.** A crate's own files are taken whole. Standard texts are per licence, only where there are no files |
| **Less is more** | N5 had the generator read font name tables, so it needed a TrueType parser for four fonts that change rarely | **N5: read once, when the entry is written**, pinned by hash |
| **Users not confused** | A reader finding a crate in a list of 403 could not tell which of some 200 texts is its licence. And "used under the licence named for it" was unclear for `MIT OR Apache-2.0` | **§3: numbered texts**, each crate line naming its numbers. **The head** says that a choice means every offered text is reproduced |
| **Clean; one source of truth** | The licence set is `deny.toml`'s `allow`, mirrored by `packaging/notices/licences/` and held equal by T6. aaai's own files come from the root through links (T8). Fonts have one list. The notice file is derived and not committed (N7) | None needed |
| **Design before implementation** | Step 0 was a measurement only, and it changed the design before any code was written | None needed |
| **Sophisticated, not over-built** | No SPDX parser, no licence recognition, no new tool, standard library only, one file for all artifacts | None needed |

**Residual risks, recorded:** non-font assets are not guarded (§4).
Iced-Icons' glyph sources are inferred (§4). Over-listing across targets is
deliberate (§2).

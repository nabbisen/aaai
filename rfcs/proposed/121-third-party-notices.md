# RFC 121 — Third-Party Notices in Every Release Artifact

**Status.** **Proposed** 2027-01-02. Closes **RISK-008** (release artifacts
carry no third-party licence notices). Release-blocking for `0.44.0`
(`ROADMAP.md`, *Next cut*, step 2). Two decisions for the owner (§8).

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
| Fira Sans Regular | `iced_graphics` 0.14 (`fira-sans`, on by iced's defaults) | all | SIL OFL 1.1 (to be confirmed from the font's own name table, §4) |
| Iced-Icons | `iced_graphics` 0.14 | all | **not stated anywhere in iced's repository** (§4) |
| Cantarell Regular | `sctk-adwaita` 0.10 (`ab_glyph`, on through winit's Wayland decorations) | Linux | SIL OFL 1.1 (to be confirmed, §4) |
| snora-marks | `snora-interaction` 0.78 | all | snora's own, made by their script; the crate is Apache-2.0 (§8, decision 2) |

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
   Each part is used under the licence named for it; the licence texts
   follow." Nothing else.
2. **Crates**: one line each, sorted by name then version:
   `name version — licence taken — repository`.
3. **Fonts built into the GUI**: the same line for each font (§1's table), with
   its copyright line.
4. **Licence texts**: each distinct text **once**, followed by the crates and
   fonts that use it, **each with its copyright line**.

**Rules.**

| # | Rule |
|---|---|
| N1 | **Complete.** Every third-party crate in §1's walk appears, by name and version. Nothing outside it appears, except that the generator's view of the graph may be wider (build-only crates), never narrower |
| N2 | **The licence taken.** For an `OR` expression, the first of **MIT, Apache-2.0**, then the rest of `deny.toml`'s `allow` in its order, that the expression offers. For `AND`, every part. The set of licences is `deny.toml`'s `allow`, and nothing else: **that list is the one source** (RFC 119). If the generator needs its own copy, a check proves the two equal |
| N3 | **The text is the crate's own** when the package has a licence file: it carries the crate's copyright line. When the package has none, the licence's standard text is used, and the crate's line says so and names its holders from the package's `authors`, else its `repository` |
| N4 | **Every `NOTICE` file** in a shipped package is reproduced whole under that crate (none today) |
| N5 | **Every font built in appears with its licence text and its copyright line**, read from the font itself (name table ID 0, copyright; ID 13, licence) |
| N6 | **Offline and reproducible.** Generated from `Cargo.lock` and the fetched sources only, with no network after `cargo fetch`. The same commit gives the same bytes |
| N7 | **Not committed.** It is derived from `Cargo.lock` and one committed list (§4); a committed copy would be a second source to drift. It is generated in CI on every push (so a dependency bump that breaks it fails its own review, not the release) and again in the release build |

## 4. Fonts: one committed list, and a guard

**`packaging/notices/fonts.toml`** is the one place fonts are recorded. One entry
per font file found in a shipped crate's package:

- `crate`, `path`: which file.
- `shipped`: `true` if compiled in, with the target(s); `false` with the reason
  (`tests`, `examples`, or "not named by any `include_bytes!`").
- For a shipped font: `licence` (SPDX id), `copyright` (read from the font), and
  the licence text's file beside it in `packaging/notices/`.

**The guard (a CI check, test-first):** every file with a font extension
(`.ttf`, `.otf`, `.ttc`, `.woff`, `.woff2`) in the package of any crate in §1's
walk must have an entry. A dependency bump that brings a new font fails until
someone has looked at it. This is the check `cargo-deny` cannot make.

**Iced-Icons.** The dev team reads its name table. If it names a licence and
holder, they go in. If it names none, the font is part of iced's repository
and is taken under iced's MIT licence ("Copyright 2019 Héctor Ramón, Iced
contributors"). The architect decides that from the reading, not now.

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
| T1 | **The notice file names exactly the crates §1's walk finds.** The walk is independent of the generator: `cargo metadata` per release target, normal dependencies from `aaai-cli` and `aaai-gui`. Missing is a failure. Extra is allowed only for build-only crates | one crate's entry deleted from the output |
| T2 | Every entry has a non-empty licence text, and its licence is one N2 allows | one entry's text emptied |
| T3 | Every entry without a licence file in its package says so and names its holders (N3) | the `authors` line removed from one |
| T4 | **The font guard** (§4) | a font file added to a fixture crate's package |
| T5 | Every shipped font in `fonts.toml` appears in the notice file with its text (N5) | one font's entry removed |
| T6 | If the generator has its own licence list, it equals `deny.toml`'s `allow` | a licence added to one list only |
| T7 | **Every archive holds exactly**: its binaries, `LICENSE`, `NOTICE`, `THIRD-PARTY-NOTICES.txt`, at the root. Checked in `release.yaml` before upload | the copy of `NOTICE` removed from one archive's step |
| T8 | Each of our crates' packages holds `LICENSE` and `NOTICE`, equal to the root's (§5) | one link removed |

T1–T6 run in CI on every push, in one job (`notices`). T7 runs in the release
build; it is proved once on a branch by a dry run of the archive steps (no tag,
no upload). T8 runs with T1–T6.

## 7. How it is built

**Step 0, a measurement before anything is built.** `cargo-about` (Embark
Studios, who also make `cargo-deny`; MIT OR Apache-2.0; 0.9.3 of 2026-10-26,
declaring Rust 1.88) is the expected generator. Its documentation does not say
what it does with a crate whose package has no licence file, and that is 55 of
ours. The dev team runs it on our graph, pinned and installed as
`cargo-deny` is (`ci.yaml`), with `--locked --offline --fail`, on 1.91, and
reports:

1. Does it build and run on 1.91?
2. What it emits for three of the 55 (`iced_core`, `snora`, `objc2` 0.6):
   the standard text, nothing, or a failure?
3. Can its template reach each crate's `authors` and `repository` (N3)?
4. Does it touch the network with `--offline`?
5. **T1 against its output**: which crates it drops or adds, and why.

**The architect decides from that report.** If it meets N1–N6, it is the
generator, with a template of ours and `about.toml`. If not, the fallback is a
small generator of our own over `cargo metadata` and the fetched sources, which
T1–T6 already specify. It is not chosen in advance.

Then, each step committed and sent for review:

1. T1–T6 and T8 red, with the fonts list.
2. The generator, and the `notices` job in `ci.yaml`: green.
3. The links (§5).
4. `release.yaml`: the three files into every archive, T7, and the branch dry
   run.
5. `docs/`: one paragraph in the installation pages, English and Japanese,
   on where the notices are. RFC 119 §5's wrong sentence corrected.

## 8. Decisions for the owner

| # | Decision | Recommendation |
|---|---|---|
| 1 | **Keep the two built-in fonts** (Fira Sans from iced, Cantarell on Linux from the window decorations) and carry their OFL notices, or switch iced's font feature off | **Keep them.** Carrying a notice is what the OFL asks and costs one entry each. Switching Fira Sans off changes the default font of every screen, which RFC 115's layout harness would then have to re-measure, for no gain to users. Cantarell draws the window title on Linux (Wayland); dropping it means reworking iced's default features, for the same lack of gain |
| 2 | **A short letter to snora** (drafted): ask that every snora crate publish its `LICENSE`, and that `snora-marks.ttf`'s licence be stated | **Send it.** Today every app using snora ships five crates with no licence file, and a built-in font whose licence is only implied by the crate's. The fix is theirs and small, and it helps every app team. We do not wait for it: N3 covers us meanwhile |

## 9. Out of scope

- An "Open-source licences" screen inside the GUI. The file beside the binary
  meets the terms; a screen is a feature, and can be proposed on its own.
- Source offers: no copyleft licence is in the graph (RFC 119), so none is
  needed.

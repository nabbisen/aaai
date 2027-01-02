# RFC 121 — handoff: build the notices (dev team)

**From.** architect · **Date.** 2027-01-02
**RFC.** `rfcs/accepted/121-third-party-notices.md`: §2–§7 are the
specification. This file only orders the work.
**Start now: the owner accepted RFC 121 on 2027-01-02.** Read §10 first. The
acceptance check added four things: N8 and T9 (third-party text is checked
before it is copied), a `sha256` per font, numbered texts, and N2 and T2
split by case. If the owner names a time for the level-3 session of RFC 115
§S2b, that session comes first.

## Steps

Each step is one commit. After each one, **commit locally and send a review
request**; nothing is pushed unreviewed.

### 1. Inputs and checks, red

- `packaging/notices/licences/<SPDX id>.txt`: one standard text for each id in
  `deny.toml`'s `allow` (11 today), from SPDX's `license-list-data`, at a
  tag you pin. Its placeholder copyright line is removed (N3).
  `packaging/notices/licences/README.md` records the source, the tag, and
  that the lines were removed.
- `packaging/notices/fonts.toml`, and `packaging/notices/fonts/OFL-1.1.txt`.
  One entry for **every font file in a shipped crate's package** (§4), each
  with its `sha256`: the
  four shipped ones from RFC 121 §1's table, with their lines as read, and the
  rest as `shipped = false` with the reason. Iced-Icons as §4 decides.
- `scripts/tests/` (`unittest`, standard library, `python3 -I`): **T1–T6, T8
  and T9**, plus a fixture case for each mutation in §6's table. They run and
  **fail**, because the generator does not exist yet. Report the red output.

### 2. The generator, green, and the `notices` job

- `scripts/third-party-notices.py`, as RFC 121 §7 outlines. Arguments: the
  output path and the version string. Nothing else.
- `ci.yaml`: a job `notices` on `ubuntu-latest`, on the 1.91 toolchain like
  the others. It runs `cargo fetch --locked`, the generator, then the tests.
  It uploads the generated file as a workflow artifact, so a reviewer can read
  it. No cache and no new action.
- Run it twice and compare the bytes (N6).
- Report the file's size and its counts: crates, distinct texts, standard-text
  entries, fonts.

### 3. Our crates carry `LICENSE` and `NOTICE` (§5)

Symbolic links in `crates/aaai`, `crates/aaai-cli` and `crates/aaai-gui`. T8
goes green.

### 4. The archives

In `release.yaml`, every archive gets the three files at its root: `LICENSE`,
`NOTICE` and `THIRD-PARTY-NOTICES.txt`. Generate the notices file **once**, in
a job before the build matrix, and pass it to each build job as an artifact.
Then T7 runs in each build job, before upload.

Prove it on a branch (`rfc121-dry-run`): `workflow_dispatch` runs the archive
steps without the release job, and nothing is published. Send the run's link,
and list one archive's contents per OS. Delete the branch after review.

### 5. Documentation

- The installation pages, in `docs/src/` and its Japanese counterpart: one
  paragraph on where the notices are.
- `docs/src/threat-model.md`: the row RFC 121 §10 specifies, with T9 as
  what holds it.
- `CHANGELOG.md` `[Unreleased]`: one line.

## Local runs

The resource rules apply (`.git-exclude/rules/project-instructions-rust.md`).
The generator and its tests are light, and no Rust build is needed beyond
`cargo fetch`. CI runs the matrix.

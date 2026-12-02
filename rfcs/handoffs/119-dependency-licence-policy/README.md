# RFC 119 handoff — dependency licence check with cargo-deny

**RFC.** [`rfcs/accepted/119-dependency-licence-policy.md`](../../accepted/119-dependency-licence-policy.md)
— read §2 (the policy) and §3 (the mechanism) first. This handoff implements
them; it does not restate them.
**Status.** Accepted 2026-12-02 by the owner.
**Evidence location.** `.git-exclude/evidence/119-dependency-licence-policy/`

## 0. When to start

Any time. It touches only `deny.toml` (new), `.github/workflows/ci.yaml` and
the two threat-model pages — nothing RFC 106 Unit A, RFC 115 §S2b F or Unit B
touches. `ci.yaml` is on B0's inert list, so it needs no three-OS run of its
own. **Do not let it delay Unit A**; if you are mid-Unit A, finish that first.
Keep it a separate commit from anything else.

## 1. What I already measured (2026-12-02, cargo-deny 0.20.2)

- With no `deny.toml`, `cargo deny check licenses` reports 487 rejections —
  the red state.
- `cargo metadata --format-version 1 --locked` lists 549 packages. Every one
  declares a `license` expression; none relies on a license file.
- Sources: crates.io and the workspace's own path crates only. No git sources.
- Licences that are the **only** way to take some crate (so they must be
  allowed): MIT, Apache-2.0, `Apache-2.0 WITH LLVM-exception` (`winx`),
  BSD-2-Clause (`arrayref`), BSD-3-Clause (`tiny-skia`, `tiny-skia-path`),
  BSL-1.0 (`clipboard-win`, `error-code`), CC0-1.0 (`notify`, `hexf-parse`),
  ISC (`inotify`, `inotify-sys`, `libloading`), MPL-2.0 (`colored`,
  `option-ext`), Unicode-3.0 (`unicode-ident`, in an `AND`), Zlib
  (`foldhash`, `slotmap`, `zlib-rs`).
- Licences that appear only as one alternative beside an allowed one, and so
  **should not** be on the list: Unlicense, 0BSD, LGPL-2.1-or-later,
  GPL-2.0-only.

That is my forecast of the allow list: **eleven entries** (twelve counting the
LLVM-exception form, if cargo-deny needs it listed separately). Derive the list
yourself from the tool, not from this paragraph. If yours differs, that is a
finding — report it.

## 2. Slice — write it test-first

### 2.1 Negative controls first (§3 below), then `deny.toml`

Write the controls' expected outcomes into the evidence file **before**
writing `deny.toml`, then make them come true.

### 2.2 `deny.toml`, at the repository root

Requirements, not a template:

- `[graph]`: `all-features = true`; **no** `targets` (every platform is
  checked); dev- and build-dependencies **not** excluded (RFC 119 §2, scope).
- `[licenses]`: `allow` = the minimal list (§1); `exceptions` empty or absent;
  `unused-allowed-license = "deny"`; our own workspace crates **are** checked
  (do not set `private.ignore`), so a change to aaai's own licence also fails.
- `[sources]`: `unknown-registry = "deny"`, `unknown-git = "deny"`; crates.io
  only.
- **No `[advisories]` and no `[bans]` section**, with a one-line comment saying
  why each is absent (RFC 119 §3: cargo-audit owns advisories; bans is not
  policy).
- A header comment of at most a few lines: what this file enforces, that
  RFC 119 §2 is the policy it implements, and that changing `allow` is a policy
  change (RFC 119 §3). Give each allowed licence a one-line reason naming a
  crate that needs it, so a reviewer can see why it is there.

### 2.3 CI job in `.github/workflows/ci.yaml`

- A new blocking job beside *Security audit*, named **`Licence check`**, same
  triggers as the rest of `ci.yaml`.
- Install the same way the audit job does — `cargo install cargo-deny
  --locked` — with **no third-party action** (the audit job's comment explains
  why; follow it). **Pin the version** (`--version 0.20.2` or whatever you
  verify with): unlike cargo-audit, cargo-deny has removed config keys between
  minor versions, and an unpinned tool turns `main` red with no change of ours.
  Bumping the pin is a normal reviewed change.
- If cargo-deny does not build with the job's `1.91` toolchain, run this job on
  `stable`. Its toolchain is not our MSRV; say so in a comment.
- Command: `cargo deny --locked check -D warnings licenses sources`. `--locked`
  so the job never rewrites `Cargo.lock`; `-D warnings` so a warning fails the
  job. If either flag does not behave as described on the pinned version,
  report it rather than working around it.

### 2.4 Documentation

`docs/src/threat-model.md` §6 and `docs/ja/src/threat-model.md` §6: one short
paragraph after the opening one — licences are checked by cargo-deny against
the allow list in `deny.toml`; the policy is RFC 119 §2 (Apache-2.0 kept,
MPL-2.0 accepted, GPL/LGPL never). Point at the RFC; do not copy the list into
the docs. Update "Last reviewed" on both pages.

## 3. Negative controls — throwaway worktree, never committed

Run each against your finished `deny.toml` in a throwaway `git worktree`,
changing only the workspace `license` in the root `Cargo.toml` (it is our own
crates that change, so no network fetch is needed). Record the command, the
exit code, and the key output line for each.

| # | Workspace `license` set to | Expected |
|---|---|---|
| N1 | `GPL-3.0-only` | **fails**, naming the aaai crates |
| N2 | `LGPL-2.1-or-later` | **fails** |
| N3 | `AGPL-3.0-only` | **fails** |
| N4 | `MPL-2.0` | **passes** — MPL accepted (§2.2) |
| N5 | `MIT OR GPL-2.0-only` | **passes** — taken under MIT (§2.4) |
| N6 | `MIT AND GPL-2.0-only` | **fails** — GPL required in combination |
| N7 | `Apache-2.0`, plus a git source: `[patch.crates-io]` pointing any one dependency at its upstream repository | **fails** in `sources` (fetch needed; if the network is unavailable, say so and skip this row only) |

Changing our own licence should not trip `unused-allowed-license`: Apache-2.0
and MIT are needed by many other crates. Check that every failing control
fails **for the stated reason** (the licence or the source), not for an
incidental one. A control that passes or fails for any other reason is a
finding.

Then the positive run on the real tree: exit 0, **zero warnings**, with the
full output saved to the evidence folder.

## 4. Acceptance

1. Controls N1–N7 behave as tabled; evidence recorded.
2. `cargo deny --locked check -D warnings licenses sources` exits 0 on your
   commit, no warnings.
3. `Cargo.lock` unchanged by this commit.
4. Existing gates unaffected: `cargo +1.91 fmt --check --all`,
   `cargo clippy --workspace --all-targets -- -D warnings`, and the
   `ci.yaml` test jobs pass locally.
5. Report: the final allow list beside my forecast (§1), the pinned version,
   and the toolchain the job uses.

## 5. Commit locally and send it for review. Do not push.

The CI job proves itself only on GitHub; I push after review and watch it to
completion.

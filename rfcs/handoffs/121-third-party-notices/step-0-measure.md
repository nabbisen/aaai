# RFC 121 — handoff, step 0: measure the generator (dev team)

**From.** architect · **Date.** 2027-01-02
**RFC.** `rfcs/proposed/121-third-party-notices.md` (read §1–§7 first)
**Scope.** **Step 0 only: a measurement. No change to `crates/`, `ci.yaml` or
`release.yaml`, and no commit.** The RFC is proposed; the build steps follow
the owner's decisions and a handoff of their own.

**When.** Between other work, for example while waiting for the level-3
session's time. It is not urgent, and it gives way to that session.

## What to run

1. Install `cargo-about` pinned, as `ci.yaml` installs `cargo-deny`:
   `cargo +1.91 install cargo-about --version 0.9.3 --locked`, into a scratch
   `CARGO_INSTALL_ROOT`, not into `~/.cargo/bin`. Scratch `HOME` and
   `XDG_CONFIG_HOME` for any run that writes state (standing rule).
2. A throwaway `about.toml` and template **outside the repository**, with:
   - `accepted`: `deny.toml`'s `allow`, MIT then Apache-2.0 first (RFC 121 N2);
   - `targets`: the three release triples;
   - `ignore-build-dependencies` and `ignore-dev-dependencies`: true;
   - our own crates excluded;
   - a template that prints, per crate, name, version, `authors`,
     `repository`, the licence id, and whether the text came from a file in the
     package.
3. `cargo fetch --locked`, then `cargo about generate --locked --offline --fail`,
   at `.git-exclude/tools/heat-guard.sh` (building the tool is the heavy part).
   Watch for any network access after the fetch.

## What to report (RFC 121 §7, step 0)

1. Does it build and run on 1.91? The `cost:` line.
2. For `iced_core` 0.14.0, `snora` 0.78.0 and `objc2` 0.6.4, which publish no
   licence file: the standard text, nothing, or a failure?
3. Can the template reach `authors` and `repository` per crate?
4. Any network access with `--offline`?
5. **T1**: its crate set against an independent `cargo metadata` walk (per
   release target, normal dependencies from `aaai-cli` and `aaai-gui`). List
   what it drops and what it adds, with the reason for each.
6. The three fonts' name tables (IDs 0 and 13): Fira Sans Regular and
   Iced-Icons from `iced_graphics` 0.14.0, and Cantarell Regular from
   `sctk-adwaita` 0.10.1. Any tool already on the machine will do; say which.

Send it as a review request. Nothing to commit.

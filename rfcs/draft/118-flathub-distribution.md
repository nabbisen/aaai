# RFC 118 — Flathub Distribution

**Status.** **Draft** — opened 2026-11-22. The owner decided on 2026-11-22:
*"I dropped AUR support idea. Alternatively, we will publish on Flathub."*
Moves to `proposed/` after §7's decisions and §6's feasibility spike.
When accepted, it **amends RFC 095 §9** (the v1 distribution set, gate D0 —
the approved v1 baseline).

**Tracks.** RFC 095 §9; M4C (release automation and operations); gates C1
(whole release workflow green) and R1 (independent review clean).

**Design owner.** high-capability model · **Decision owner.** nabbisen, project
owner · **Proposed implementer.** mid-capability model for everything upstream,
after the spike. **The Flathub manifest, the submission and every word on
Flathub are the owner's own (§9.1).**

---

## 1. Summary

Flathub is a reviewed store for Linux desktop applications, distributed as
Flatpaks: sandboxed packages built from source on Flathub's own builders.
Publishing there gives aaai a store presence on most Linux distributions. It
replaces the AUR idea; nothing in the repository ever implemented or mentioned
AUR, so nothing needs retiring.

RFC 095 §9 lists crates.io, GitHub Release archives, a source build and the
maintainer tarball as the v1 distribution set, and §9.2 defers the Microsoft
Store. **Flathub belongs beside the Store in §9.2**, for the same reasons: it is
a reviewed listing with its own metadata, screenshots and permanent identity.
§7 decision 1 asks whether it should instead enter the v1 set.

**One question decides most of the design: how a sandboxed aaai reaches the
folders it audits (§4).** That question can only be answered by building one,
so this RFC ends in a spike (§6), not an implementation.

## 2. What Flathub requires of us

| Artefact | Notes |
|---|---|
| **An application ID** | Reverse-DNS, **permanent once published**, and tied to a domain or code host we can prove we control. §7 decision 2 |
| **A Flatpak manifest** | A current freedesktop runtime, the Rust SDK extension, and **an offline build**. Flathub's builders have no network, so all ~530 crates in `Cargo.lock` are vendored as a generated `cargo-sources.json`, **regenerated every release** |
| **Sandbox permissions** (`finish-args`) | The declared access. Flathub reviews each one against a justification. §4 |
| **AppStream metainfo** | Description, `Apache-2.0` license, content rating, release list, screenshots, developer, URLs. Validated by `appstreamcli` — installed here |
| **A desktop entry and an icon** | The icon must be SVG or a PNG of at least 256 px (logolig's experience: install only the size you need; they ship 512 px). **We have none suitable**: `packaging/windows/assets/` holds Windows tile PNGs, 150 px at most. The desktop file is named after the ID, and **the window's application id must equal the ID**, so the desktop entry matches the window. aaai sets none today (`crates/aaai-gui/src/main.rs`) |
| **Submission** | A pull request to Flathub's submission repository; on acceptance Flathub creates a repository for the app, and **every later release is a pull request there** |
| **Linting** | `flatpak-builder-lint` must pass |

## 3. What it changes for us — known before the spike

- **Settings and recent projects move.** Inside the sandbox `XDG_CONFIG_HOME`
  is remapped under `~/.var/app/<app-id>/`, so `dirs::config_dir()` resolves
  there. A Flatpak install has its own settings and its own recent-project list,
  separate from a native install. The location table in
  `crates/aaai/src/profile/prefs.rs` and `PRIVACY.md` must say so.
- **No network permission — and the sandbox enforces it.** The manifest will
  not request `--share=network`. `PRIVACY.md`'s no-network claim then becomes
  something the platform enforces, not just a code property, and a reviewer
  can check it in one line.
- **"Match system" works through the portal.** RFC 116 kept iced's
  `linux-theme-detection`, which reads the desktop's colour scheme through the
  XDG desktop portal — the channel a sandboxed app is meant to use. RFC 116's
  decision X was the right one for this.
- **Rendering.** `--device=dri` for the GPU renderer; the tiny-skia fallback
  renders without it.
- **Architecture.** x86_64 only at first, matching RFC 095's Linux archives.
  Flathub also builds aarch64 by default; exclude it until it is tested.
- **The release process gains a step**: regenerate `cargo-sources.json`, and
  open the pull request on Flathub's repository for the app. `RELEASING.md`
  records it. Automating it is a separate, later task, as for MSIX.

## 4. The deciding question — how aaai reaches the folders it audits

aaai reads two user-chosen folders recursively and writes a definition file and
reports where the user chooses. Under `docs/src/threat-model.md`, the audited
folders are untrusted (boundary B1), and aaai never modifies them (T6).

| Option | How | Assessment |
|---|---|---|
| **(a) Portal only** — no filesystem permission at all | The folder picker goes through the desktop's file-chooser portal, which grants access to exactly the folder chosen; saving goes through the same portal. `rfd`, our picker library, **already uses the portal by default** (its `xdg-portal` feature) | **Recommended, if the spike passes.** aaai can read nothing the user did not pick, which is the sandbox expressing our own threat model. The CLI cannot work this way (its paths come from the command line), so the Flatpak offers the GUI only; CLI users have crates.io and the release archives |
| **(b) Read-only home** (`--filesystem=home:ro`) plus portal saves | Static read access to the home directory, nothing writable | **Fallback** if (a) fails. Read-only matches T6. Flathub lists it as broad access |
| **(c) Full host access** (`--filesystem=host`), as some diff tools do | Everything, read-write | **Rejected.** Broader than aaai needs, and write access contradicts T6 |

**Why (a) needs a spike, not an assumption.** A folder granted through the
portal is presented through a FUSE filesystem, and our walker has three
properties that FUSE could disturb:

- it rejects entries on another device than the selected root
  (`crates/aaai/src/diff/path_boundary.rs`, `classify_directory`);
- it records links instead of following them, and threat-model T1 depends on
  that;
- the recent-project list stores paths, and a portal path is only useful if the
  grant survives a restart.

If any of these fails, (a) fails, and the choice is (b).

## 5. What this RFC does not change

The CLI and GUI behaviour, the formats, the existing channels, and the Microsoft
Store plan (RFC 095 §9.2).

## 6. The feasibility spike

**Needs** `flatpak` and `flatpak-builder` installed, and the Flathub remote
added (§7 decision 4). Built locally, never submitted. Run by the dev team in a
scratch location, with the manifest and metainfo kept uncommitted until review.

| # | Question | Pass when |
|---|---|---|
| S1 | Does the walker audit a portal-granted folder correctly? | The device check passes inside the grant; a link inside it is recorded as `AAAI-PATH-LINK`, not followed; the result matches a native run over the same folder |
| S2 | Do recent projects survive a restart? | A folder picked in one session opens from Recent projects in the next |
| S3 | Does "Match system" follow the desktop? | It resolves through the Settings portal inside the sandbox |
| S4 | Do both renderers work? | The GPU renderer with `--device=dri`; tiny-skia without it |
| S5 | Is the network unreachable? | The manifest requests no network, and `flatpak info --show-permissions` confirms it |
| S6 | Does the packaging validate? | `flatpak-builder-lint`, `appstreamcli validate` and `desktop-file-validate` pass |

S1 decides §4: a pass keeps (a), a fail moves to (b).

## 7. Decisions for the owner

| # | Decision | Recommendation |
|---|---|---|
| 1 | **When** — in the v1 distribution set, or deferred beside the Microsoft Store? | **Deferred, beside the Store, with design and spike now.** A Flathub listing is public and its screenshots should show the accessible GUI that RFC 106 and RFC 115 are building. The roadmap's release posture also rules out store-submission claims before v1. As with MSIX, publish "when it is matured" |
| 2 | **Application ID** — permanent once published | **`io.github.nabbisen.aaai`.** Flathub verifies a `io.github.<user>` ID from the GitHub account itself, with no domain to prove. Choose a domain-based ID only if you want the listing tied to a domain you own rather than to GitHub; it cannot be changed later |
| 3 | **File access** — §4 | **(a) portal only, GUI only**, contingent on spike S1; **(b) read-only home** if S1 fails |
| 4 | **Install `flatpak` and `flatpak-builder` on this machine**, and add the Flathub remote, for the spike | **Yes, when you schedule the spike** — it is a system package install, so it is yours to do. The spike is independent of the GUI work and can run in parallel with it |

| 5 | **Flathub's AI policy (§9.1): you write the manifest, open the submission, fill its template, record a short video of the Flatpak running, answer the reviewers, and accept the collaborator invitation (two-factor authentication on, within a week).** No AI may write or automate any of it | **Yes; there is no compliant alternative.** The design keeps your part small: everything upstream (desktop file, metainfo, icon, validation in CI, the update patch) is prepared for you; the manifest is written once, by you; each update is a patch you check and apply (§9.3). The AI disclosure is by area and extent, in your words; I will give you the factual list of areas to base it on |

## 8. Sequencing

Design now (this draft). Spike once the tooling exists — it touches nothing the
GUI programme touches. The icon, metainfo and screenshots follow RFC 106 and
RFC 115 §S2b–§S4, so the listing shows the finished UI. Submission when the
owner judges the app matured.

## 9. Design input: logolig's first publication and updates (2026-12-23)

logolig published `io.github.nabbisen.Logolig` (Rust, iced) and has updated it
twice. Their letter:
`.git-exclude/upstream/logolig/receive/logolig-to-app-teams-flathub-publication-and-update-2026-12-23.md`.
It is their experience, not Flathub's documentation. **Re-read
docs.flathub.org before submitting.** What it changes here:

### 9.1 The AI policy decides who does what

Flathub forbids AI tools from opening or automating submission pull requests
and from writing their descriptions, commit messages or review replies.
Manifests must contain **no AI-generated or AI-assisted content**. Other
AI-generated material in the project must be **disclosed, by area and extent**.
logolig's first, shortened disclosure was questioned by a reviewer. So:

- **The spike's manifest (§6) is a throwaway.** It proves feasibility and is
  never the base of the submitted one. The owner writes the submitted
  manifest from Flathub's documentation, not from ours.
- **Upstream stays ours to build:** the desktop file, the metainfo, the icon,
  CI that validates them, and the update job (§9.3). They are disclosed.
- **The policy names *submission* pull requests, not updates.** logolig treats
  updates the same way and has asked Flathub. We follow their answer when it
  comes, and until then a human does updates too.

### 9.2 Upstream, before submitting

- **App ID `io.github.nabbisen.aaai`** (decision 2) equals the repository name
  exactly, so logolig's letter-case question does not arise for us.
- **Metainfo:** `appstreamcli validate --strict` (warnings fail, as on
  Flathub); a screenshot URL **pinned to a tag**, never `main`; a `<release>`
  entry for every version. CI checks that the newest entry equals the
  workspace version, and the release check that its date is near the tag's.
- **The window's application id** is set to the ID (iced's Linux window
  settings).
- **Runtime:** a current `org.freedesktop.Platform` with the `rust-stable` SDK
  extension; `cargo --offline build --release --locked`.
- **`cargo-sources.json`** is generated from the **tag's** `Cargo.lock` by
  flatpak-builder-tools' cargo generator, **pinned by commit and checksum**:
  an unpinned generator is a supply-chain hole.
- **Single architecture:** `flathub.json` restricts the build to x86_64 (§3).

### 9.3 Updates: prepared by CI, taken by a human

Flathub's external-data-checker cannot regenerate `cargo-sources.json`, so it
cannot update a Rust app by itself. Of the two patterns logolig found, **we
take theirs**: on each release tag, a CI job regenerates the sources, rewrites
the manifest's `tag` and `commit`, builds and lints the Flatpak, and uploads a
patch with a report (old and new tag and commit, the patch's SHA-256, the lint
result). No token and no write to Flathub from CI. A human checks the hash,
applies the patch in a fresh clone, and opens and merges the pull request.

- **Evidence only:** the job never blocks the release (crates, archives,
  MSIX). A failure is fixed forward; a released tag is never moved.
- **The release rehearsal runs the same job** on the release commit. logolig's
  1.34.0 job failed on the real tag because a renamed crate was only ever
  tested against a synthetic fixture. A rehearsal that skips the job cannot
  catch that class of defect.
- **Lint inside the cache directory**, not `/tmp`: the linter's sandbox
  cannot see `/tmp`.
- **Give the human runnable commands** with real paths, no placeholders.

### 9.4 The submission mechanics, for the owner

A branch from `new-pr` in a fork of `flathub/flathub`, holding exactly the
manifest and `cargo-sources.json` in a folder named after the ID. A pull request
against `new-pr`, titled `Add io.github.nabbisen.aaai`. The bot test-builds it;
comment `bot, build` after each push. A reviewer merges with
`/merge head=<sha>`, which needs a green test build of that exact head. The bot
then creates `flathub/io.github.nabbisen.aaai` and invites the submitter.
The submission pull request then shows as closed, not merged; that is normal.

### 9.5 Not adopted now

logolig's release pipeline (signed annotated tags, crates.io Trusted
Publishing, a rehearsal run) is a candidate for M4C, release automation. It is
not part of this RFC.

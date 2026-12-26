# RFC 120 — Release Pipeline: One Tag Publishes Everywhere

**Status.** **Accepted** — the owner accepted §6's four decisions as
recommended on 2026-12-26 (*"Accepted as recommended."*), including building
the pipeline now with the Store switched off. Opened the same day, after
omriss's letter and the owner's creation of the `microsoft-store` environment.
Implementation follows the `0.44.0` cut (§5). When the Store is switched on,
this **amends RFC 095 §9.2** (deferred distribution).

**Tracks.** M4C (release automation); gates C1 (whole release workflow green)
and R1 (independent review clean).

**Design owner.** high-capability model · **Decision owner.** nabbisen, project
owner · **Proposed implementer.** mid-capability model, after §6

**Design input.** omriss, which released 0.19.0 on 2026-12-26 through this
shape: GitHub Release, two crates and a Store submission from one tag, with
nothing done by hand after the tag.
`.git-exclude/upstream/omriss/receive/omriss-to-app-teams-release-pipeline-2026-12-24.md`.
It is their experience. Re-read GitHub's, crates.io's and Microsoft's
documentation before building.

---

## 1. Where we are

| Channel | Today |
|---|---|
| GitHub Release archives | `.github/workflows/release.yaml`, on a version tag: build matrix, archives, a release. Works, but checks nothing before it publishes |
| crates.io | By hand, per `RELEASING.md`: three `cargo publish` in order, with a token on the maintainer's machine |
| MSIX | `.github/workflows/windows-msix.yaml`, **parked**: manual trigger only, a broken SDK lookup in `make-msix.ps1`, and four placeholder assets |
| Microsoft Store | Deferred (RFC 095 §9.2). No submission has been made |
| Environments | `github-pages`, and `microsoft-store` (five secrets, **no deployment rule**, §6 decision 2) |

## 2. The design, adapted from omriss

**Rules.**

1. **Only a pushed tag publishes.** A manual run is always a dry run that
   rehearses every step that needs no secret, on the real runners. There is no
   *dry run* checkbox: a box that can be unticked either misleads or publishes.
2. **One owner act.** The owner authorizes the version in words. The architect
   records that authorization, dated, in the decision log, then pushes the tag.
   No approval click: it would be the same decision twice, and a gate that
   waits for nobody lies.
3. **Every check runs before the first irreversible step.** That includes
   whether the Store accepts our sign-in, and whether a draft submission is
   already pending there.
4. **No long-lived tokens where avoidable.** crates.io by trusted publishing
   (OIDC). The Store's secrets live in the `microsoft-store` environment, which
   only release tags may enter.
5. **Every action pinned to a commit SHA**, and **every tool those jobs
   download pinned by hash**. `msstore` is installed at a fixed version and
   checked against a SHA-256 kept in the repository, because the official
   action installs `latest` and that program receives the Store secret.

**Jobs.**

```
verify ─┬─ build (Linux, macOS, Windows archives) ─┐
        ├─ msix (Windows) ─ windows-checks          ├─ store-check ─ release ─ crates ─ publish
        └─ notices (RISK-008)                       ┘   (env: microsoft-store)  (env:       (env:
                                                                  (env:         crates-io)  microsoft-store)
                                                                  github-release)
```

| Job | What it guarantees |
|---|---|
| `verify` | The tag equals `Cargo.toml`'s version and the MSIX manifest's (`X.Y.Z.0`); the tagged commit is on `main`; the dated `CHANGELOG.md` section exists |
| `build`, `msix`, `windows-checks` | They build exactly what ships, on real runners, and test it |
| `notices` | **RISK-008:** every artifact carries the third-party licence notices. Its design is RISK-008's own and comes first (§5) |
| `store-check` | Read-only: the five secrets are present, sign-in works, the product is ours, **and no submission is pending**. `msstore publish` silently deletes a pending draft. Passes with a notice when the Store is switched off |
| `release` → `crates` → `publish` | Each needs every check, and the one before it. A rerun skips what already exists, so a rerun is always safe. `crates` publishes `aaai` → `aaai-cli` → `aaai-gui`. `publish` sets the Store's *What's new* to one generated line linking the GitHub Release, in Microsoft's documented order (create → update → upload → commit) |

**The Store switch.** A repository variable `STORE_PUBLISH`. Until it is
`true`, the Store steps do nothing and the MSIX is still a complete artifact.
So **the pipeline can be built and proved before the Store decision** (§6
decision 1).

**Tests of the workflow itself.** Parse `release.yaml` in CI and fail when a
publishing job can run on a manual run, stops needing a check, loses its order,
or gains `id-token: write` outside `crates`; and so on, as omriss's §5 lists.
Prove each rule by a mutation that must turn the check red. The scripts are
tested against a fake `msstore` and a faked crates.io, and **rehearsed on
`windows-latest` in every dry run**: omriss's script would have printed a
credential unmasked there, because of a `\r`, while passing on Linux.

## 3. What we take from omriss's lessons, by name

- An environment named in a workflow but not created **exists with no
  protection**. List the environments before every tag.
- **Prove a protection by trying to break it**: a throwaway branch named
  `0.0.0-env-probe` that every protected environment must refuse.
- Mask the Store's upload address (`FileUploadUrl`) the moment it is read, keep
  it in a file, and never print the CLI's output.
- Every job that calls a script needs its own checkout; a dry run that skips a
  job cannot show that it lacks one.
- Poll runs every minute or two. Several watchers at once exhaust the account's
  API limit.

## 4. One-time setup, the owner's

1. **Done 2026-12-26:** the `microsoft-store` environment and its five secrets.
2. **Done 2026-12-26, by the architect under decision 2:** the tag-only
   deployment rule (`tag:[0-9]*.[0-9]*.[0-9]*`) on `microsoft-store`, and
   `github-release` and `crates-io` created with it. The five secrets were
   intact after it. **Proved by breaking it:** a throwaway branch
   `0.0.0-env-probe` holding only a probe workflow was refused by all three
   before any step ran (*"is not allowed to deploy … due to environment
   protection rules"*), and a control environment with the same pattern as a
   *branch* rule accepted it. Then the branch, the run, its four deployment
   records and the control environment were deleted. No real tag was pushed,
   and no step read a secret.
3. **Done 2026-12-26 (owner, by their report):** **crates.io trusted publishing**, for each of the three crates: repository
   `nabbisen/aaai`, workflow `release.yaml`, environment `crates-io`. Only a
   signed-in crate owner can do it, and nobody can verify it from outside: the
   first publishing run is the proof.
4. **`STORE_PUBLISH = true`**, when §6 decision 1 says so.

## 5. Sequencing

1. **`0.44.0` is cut the current way** (`ROADMAP.md`, *Next cut*). It is
   already waiting on RFC 115 §S2b, RISK-008 and the housekeeping. Holding it
   for a new pipeline would leave two months of unreleased work waiting
   longer.
2. **RISK-008 first**, in any case: the `notices` job only runs what RISK-008
   designs.
3. **This pipeline after the cut, with the Store switched off.** Its first real
   run is `0.45.0`: GitHub Release and crates.io through it, the MSIX built and
   checked but not submitted.
4. **The parked MSIX revived inside it:** the SDK lookup fixed, and real
   assets at the sizes `packaging/windows/README.md` lists.
5. **The Store switched on** when the owner judges the app mature (decision 1).

## 6. Decisions for the owner

| # | Decision | Recommendation |
|---|---|---|
| 1 | **When aaai goes on the Microsoft Store** | **Build and prove the pipeline now, with the Store switched off. Switch it on when you judge the app mature.** The listing's screenshots should show the finished accessible GUI, including RFC 115 §S3's text size, as for Flathub (RFC 118 decision 1). The roadmap also rules out a Store submission before v1's milestone 7; switching on amends that and RFC 095 §9.2. Choosing now costs nothing: the switch is one variable |
| 2 | **Add the tag-only deployment rule to `microsoft-store` now**, and create `github-release` and `crates-io` with the same rule | **Yes, now.** Today any branch's workflow that names `microsoft-store` can read the five secrets. No workflow names it yet, so nothing has leaked, but the rule should exist before the first workflow that does. I can apply it with the commands in omriss's §2.1 and prove it with their probe, if you authorize it |
| 3 | **crates.io by trusted publishing**, replacing the token in `RELEASING.md` | **Yes.** No token exists to leak. It needs your one-time setup on crates.io (§4.3) |
| 4 | **The one owner act** is your authorization in words, recorded by me before I push the tag | **Yes.** It is how releases already work here; the pipeline only removes the steps after it |

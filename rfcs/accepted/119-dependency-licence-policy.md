# RFC 119 — Dependency Licence Policy

**Status.** **Accepted** — the owner approved the policy and the mechanism on
2026-12-02. Lives in `rfcs/accepted/`; the folder is the source of truth for
this state (RFC 000).

**Tracks.** C0 (dependency audit clean or exceptions formally accepted) —
extends it from security advisories to licences.

**Design owner.** high-capability model

**Decision owner.** nabbisen, project owner

**Proposed implementer.** mid-capability model

**Handoff.** [`rfcs/handoffs/119-dependency-licence-policy/README.md`](../handoffs/119-dependency-licence-policy/README.md)

**Touches.** `deny.toml` (new, repository root), `.github/workflows/ci.yaml`,
`docs/src/threat-model.md` §6, `docs/ja/src/threat-model.md` §6.

---

## 1. Problem

The project wants to state: *"The dependencies and their licences are checked
with `cargo-audit` and `cargo-deny`."* On 2026-12-02 only the first half was
true:

- `cargo audit` runs on every push and pull request to `main`
  (`ci.yaml`, job *Security audit*) and fails on a vulnerability.
- **Nothing checks licences.** There is no `deny.toml` and no workflow runs
  `cargo deny`. Run unconfigured, `cargo deny check licenses` rejects all 487
  licence findings, because nothing is allowed.

The graph itself is clean (549 packages, inventoried 2026-12-02 from
`cargo metadata --locked`): almost all permissive; two crates under MPL-2.0
(`colored`, `option-ext`); two that offer GPL or LGPL only as one alternative
beside MIT or Apache-2.0 (`r-efi` — `MIT OR Apache-2.0 OR LGPL-2.1-or-later`;
`self_cell` — `Apache-2.0 OR GPL-2.0-only`). Nothing has to change in the
graph. What is missing is a written policy and a machine check of it.

## 2. Policy — decided by the owner, 2026-12-02

1. **aaai stays Apache-2.0.** Every dependency must be usable under a licence
   that lets aaai be distributed, as source and as binaries, under Apache-2.0.
2. **MPL-2.0 is accepted.** Its copyleft is per file: it binds changes to the
   MPL-licensed files themselves, which we use unmodified from crates.io.
3. **GPL and LGPL are never accepted**, in any version. AGPL is GPL for this
   purpose.
4. **A crate offered under a choice of licences is taken under an allowed
   one.** `r-efi` is used under MIT or Apache-2.0, `self_cell` under
   Apache-2.0. Neither is used under GPL or LGPL, so neither conflicts with
   rule 3. A crate whose *only* terms are GPL or LGPL — or that requires one of
   them in combination (`AND`) — is rejected.
5. **Everything not explicitly allowed is rejected.** The allow list is the
   whole policy; there is no deny list to keep in step with it.
6. **Every crate comes from crates.io.** No git sources, no other registries.
   A licence check is only as good as the provenance of what it reads.

The scope is the whole graph Cargo resolves for all three shipping platforms,
**including** dev- and build-dependencies. Rule 3 has no exception for code we
only test or build with; including them costs nothing today and removes a
judgement call later.

## 3. Mechanism

- **`deny.toml` is the single machine-readable source of the policy.** Its
  allow list holds exactly the licences the graph needs today (§1), each
  justified against §2, and nothing more. An allowed licence that nothing in
  the graph uses is an error (`unused-allowed-license = "deny"`), so the list
  cannot quietly grow beyond the graph.
- **The checked graph is every target and every feature.** No `targets`
  narrowing; `all-features = true`, so an optional dependency is checked before
  someone turns it on.
- **No per-crate exceptions.** A crate that fails is replaced, or the owner
  amends §2. `[licenses] exceptions` stays empty; adding one is an amendment
  to this RFC.
- **Changing the allow list is a policy change.** Adding a licence of a kind
  already accepted (another permissive licence) needs the architect's review.
  Adding any copyleft licence other than MPL-2.0 needs the owner's decision
  recorded here.
- **cargo-deny checks `licenses` and `sources` only.** Advisories stay with
  cargo-audit, so accepted advisories keep one list — `docs/src/threat-model.md`
  §6 — and not two that can disagree. `bans` (duplicate versions) is not part
  of this policy: the iced graph carries many by design, and a ban list is a
  separate decision nobody has made.
- **CI runs it as a blocking job** in `ci.yaml`, beside *Security audit*, on
  the same triggers. Unlike the audit, its result changes only when
  `Cargo.lock` or `deny.toml` changes, so it needs no weekly run.

## 4. Done when

1. `cargo deny check licenses sources` exits 0 on `main` with **no warnings**.
2. Negative controls, run once in a throwaway worktree and recorded as
   evidence, show the check rejects what §2 rejects and accepts what it accepts
   (handoff §3).
3. The CI job is green on `main`.
4. `docs/src/threat-model.md` §6 and its Japanese twin say that licences are
   checked, by what, and point here for the policy.

The sentence in §1 is then true, and may be published as:
*"Dependencies are checked for security advisories with cargo-audit and for
licences with cargo-deny on every change."*

## 5. Out of scope — recorded as RISK-008

**Third-party licence notices in what we ship.** Most of the graph is MIT or
Apache-2.0, and both require their notice to travel with copies of the
software, binaries included. aaai's release tarball, MSIX package and the
planned Flathub build (RFC 118) carry only aaai's own `LICENSE` and `NOTICE`.
Checking that licences are *acceptable* (this RFC) is not the same as
*complying with their notice terms*. That needs a generated third-party notice
file in every release artifact, and is tracked separately as RISK-008 in the
decision log, to be designed before the next binary release.

**Correction, 2027-01-02.** The archives carried neither `LICENSE` nor
`NOTICE`: only the binaries. RFC 121 §1 has the measurement and the fix.

The bundled test fonts (RFC 106 Unit A) are not crates and cargo-deny cannot
see them. They are excluded from the published package and load only under
`cfg(test)`; their OFL terms are checked by review
`.git-exclude/reviewed/094-rfc106-unit-a-bundled-fonts-decision-2026-11-30.md`.

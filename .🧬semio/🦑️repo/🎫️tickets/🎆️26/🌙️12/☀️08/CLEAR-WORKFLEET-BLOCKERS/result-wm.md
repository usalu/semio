# result-wm: workspace members as a derived projection, self-healing before admission

## What existed
A generator and a derivation already lived in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts`:
- `membersPlan` derives each owner's members from the crate manifests under the owner's declared roots
  (`[workspace.metadata.semio.repository] member-manifests`), skipping crates owned by nested or standalone owners
  (`selectPlan`) and excluding opaque directories; output is sorted by manifest path.
- `publishCargoWorkspaceMemberships` / `repo run @semio-tech/cargo-workspaces:members-write` publishes it.
- The queued preparation child (`preparedPair`) published inside its exclusive lease, i.e. only after waiting.
- Gaps: no typed verify (only "Cargo source membership is stale"), no order/canonical check, no pre-admission heal,
  the lock was refreshed only by a consumer after the queue, and discovery refused repeated entries before anything could heal them.

## Changes (all under `🗂️workspaces/🦀️cargo/`)
- `🟦️.ts`
  - `membershipTarget` (extracted from `publishMembership`): the single projection (members, exclude) shared by publication and verification.
  - `membersPlan(..., sink)`: with a sink, a nameless crate or a duplicate package name becomes a finding instead of aborting the walk.
  - `cargoMembershipFindingsV1(root, owners?, only?)`: typed, read-only verification (no write).
  - `healCargoMembershipV1(root, args, cwd, environment, control, ports?)`: selects the invocation's owner(s), drops repeated entries
    left by merges, regenerates members, then refreshes the lock through `ensureRepositoryCargoLockV1` (receipt-checked, per-workspace try-lease),
    or refuses at once with typed findings when a human decision is needed (duplicate name, nameless crate).
  - `prepareCargoWorkspaceInvocation` now calls the heal BEFORE the preparation child is spawned (so before any lease queue), but only when the
    receipt witness is not current (no cost on the hot path); a selection failure also triggers one heal and a re-select.
  - The generator is now canonical (members in sorted order) and prunes authored exclusions that name nothing any more, but keeps those that still
    name a manifest or glob (Cargo also excludes path dependencies that way; for example the framework excludes `🔲️WindowFrame` while depending on it).
    `publishSelectedCargoWorkspaceMembershipV1` (preparation) keeps retaining every authored exclusion as before.
- `🧭️membership/🟦️.ts` and `🧭️membership/🧬️schema/🔣️.json`: finding types and the language-neutral schema
  (`semio.repository.cargo-membership-findings/v1`): `missing`, `dangling` (`absent` | `not-admitted`), `duplicate-name`, `nameless`, `order`, `exclude-missing`.
- `../📖️texts/🔣️.json`: English and German lines for every finding, the unhealable refusal and the heal report.
- `📋️project.json`: new target `members-verify`, routed as `repo verify cargo-members`; `members --verify [--json]` in `🧪️tests/🔬️script-commands/🟦️.ts`.

Operations: verify `repo verify cargo-members [--json]` (or `repo run @semio-tech/cargo-workspaces:members-verify`),
regenerate `repo run @semio-tech/cargo-workspaces:members-write`; self-heal is automatic in every cargo door that prepares owners.

## Tests
- `🧪️tests/🧭️membership/🟦️.ts` with the language-neutral fixture `🧪️tests/🧫️fixtures/🧭️membership/🔣️.json`
  (clean, missing, dangling absent, dangling not-admitted, duplicate-name, order, standalone listed, standalone exclusion missing).
  Per case: typed findings equal the fixture and satisfy the schema (Ajv), heal output parsed by Bun.TOML equals `@iarna/toml`, and real
  `cargo metadata --offline --no-deps` (third-party oracle) accepts the healed tree with the expected member count; heal is idempotent,
  the lock port is called once per healed owner and never for a clean tree, manifest queries never heal, repeated entries are healed, authored exclusion retention is exact.
- Result: 17 pass, 0 fail (membership + dedupe suites). Existing `🧪️tests/🟦️.ts` publication test (prunes vanished exclusions) passes its pruning
  expectation again after the retention rule above; its live-tree test previously failed on the drift fixed below.
- TS/Rust parity: there is no Rust implementation of workspace membership (the one `member-manifests` reader in `🏗️build/🔬️test-file/🧭️runner/🗂️workspace/📜️manifest/🦀️.rs`
  only reads manifests), so no Rust twin exists to keep in parity.

## Current tree
Before: root missing 1 member (`🍎️image/🔗️attach`), framework missing 32 derived exclusions and non-canonical order, hub, `✏️s` and 15 plugin workspaces
in non-canonical order. After one `publishCargoWorkspaceMemberships(root, "write")` over all 190+ owners: 0 findings (re-verified with `cargoMembershipFindingsV1`).
Locks already contained the new crates, so no lock rewrite was needed.

## Verification status (final)
- `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- metadata --no-deps --format-version 1 --manifest-path <manifest>`:
  root exit 0 (909 members), `🧰️framework` exit 0 (546), `🌎️hub` exit 0 (340).
- `✏️s` exit 0 (25 members), `🎓️teaching` exit 0 (3 members), confirmed after the repo install landed (generation 5aec803b8d32); an earlier attempt had failed only because the reinstall was running. All five workspaces are now confirmed; none needed a fix.
- TS promotion: my own attempt exited 1 (partition group not admitted, receipt-missing for `🏗️build/⌨️command/🏃️task/🟦️.ts`); per the coordinator it landed afterwards
  in snapshot 01832131724a.
- NOT DONE: `repo verify cargo-members` end to end (`repo run` waited for a graph rebuild); it is exercised by the unit tests and a direct probe.
- Existing suites (`🧪️tests/🟦️.ts` live-tree, `🪆️ownership`) were not re-run after the tree fix; the live-tree one failed only on the drift fixed here.

### Update 12/10 after INSTALL LANDED 05:57 (lane VP)
`repo verify cargo-members` still fails to start: "SyntaxError: Export named 'defaultPlaygroundSourceCutArgumentsV1' not found" in `🛠️dev/🌱️birth/📸️cut-flag/🟦️.ts`. No file of the live tree imports that name (grep over `🧰️framework` is empty), so the pinned tool code of the installed generation 80beca077db0 is out of step with the tree; a reinstall is needed, not a source fix.

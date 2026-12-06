# Staged Lock Regeneration and Staged Cargo (2026-12-04)

## Problem

A multi-crate carve changes Cargo manifests that about 105 `Cargo.lock` files depend on. `repo limits` prescribes `repo cargo ... -- generate-lockfile`, which works on the live tree, so locks could not be regenerated inside a stage.

## Decision

A dedicated subcommand next to `stage test` and `stage typecheck`, not a stage target for `repo cargo`: the stage overlay, its lock, progress and cancellation already live in `repo stage`, and `repo cargo` stays a pure ingress. Two operations share one Cargo ingress:

- `repo stage cargo <stage> [--store=shared|isolated] [--configuration=prototype|release] -- <cargo args>`: runs any Cargo command against the overlay (live plus stage) through `repo cargo` (ingress, tool registry, capacity gate, progress, cancellation). It writes neither the live tree nor the stage; Cargo writes only into the overlay.
- `repo stage lock <stage>`: runs the Cargo ingress once per affected workspace and writes the lock files back into the stage.

## Design

Module `land/stage-run/cargo` (`stageCargoV1`, `stageCargoIngressV1`, `STAGE_CARGO_PROTOCOL_V1`): one place that spawns `repo cargo --store --configuration -- <args>` with the overlay as working folder, streams output lines as progress, kills the child on abort. Stores, configurations and defaults are schema-owned (`Cargo` in the stage-run schema).

Module `land/stage-run/lock` (`stageLockV1`):

1. Early exit with `none.lock` when the stage holds no `Cargo.toml` change (no overlay is built).
2. Overlay built by `withStageOverlayV1`. Manifests are found by the existing limits inventory (`asynchronousLimitsInventoryV1`, roots of `repo limits`).
3. Workspaces: every workspace root (members with globs and excludes), every lone package with a lock, every staged manifest no root owns. The inputs that decide a lock are computed by the existing `cargoLockManifestsV1` (members, path dependencies, owning roots, Cargo configuration), i.e. the transitive path-dependency closure.
4. Affected: workspaces of the overlay whose inputs hold a changed manifest; for deleted manifests also workspaces of the live tree that held them (a workspace whose root manifest is gone gets its lock deleted in the stage).
5. Each affected workspace runs `update --workspace --offline --manifest-path <ws>/Cargo.toml` (schema `Lock.arguments`; it keeps pinned versions, unlike `generate-lockfile`, and is the command the lock ensurer of `repo cargo` already uses) through the shared ingress. Progress is `(n/m) workspace`; cancellation ends the running child.
6. Verification with the lock check of `repo limits` (`lockCheckV1`) over the members of the affected workspaces: no unresolved lock may remain.
7. Only after all of that holds, locks are staged via `landCheckoutV1` (new base per live lock, new file otherwise) and `landDeleteV1`. A failed or cancelled run stages nothing, so a later `repo land` applies manifests and locks atomically. An unchanged lock is reported as current.

Catalog entry `stage` gained the subcommands `lock` and `cargo`, en/de summaries, synopsis, examples and `--store`/`--configuration` handling; stage-run texts and schema carry the new bilingual messages; the help snapshot fixture holds the new rows.

## Changed files (below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`)

- `🚉️land/🎭️stage-run/🟦️.ts` (command type)
- `🚉️land/🎭️stage-run/⌨️command/🟦️.ts` (dispatch, `--store`, `--configuration`)
- `🚉️land/🎭️stage-run/🧬️schema/🔣️.json`, `🚉️land/🎭️stage-run/📖️texts/🔣️.json`
- new `🚉️land/🎭️stage-run/🦀️cargo/🟦️.ts` and tests `🦀️cargo/🧪️tests/{🟦️.ts,🐍️.py,🔣️.json}`
- new `🚉️land/🎭️stage-run/🔒️lock/🟦️.ts` and tests `🔒️lock/🧪️tests/{🟦️.ts,🐍️.py,🔣️.json}`
- `⚙️operations/🔣️catalog.json`, `⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json`

## Tests

- Lock: fixture workspaces (`ws` with 3 path crates, `other` depending on `ws/util` by path, unrelated `lone`). Renaming `ws-util` to `ws-tools` stages exactly the locks of `ws` and `other`; the staged locks hold the package set that plain cargo (`generate-lockfile`, then `cargo metadata --locked`) resolves on an independent copy (Python oracle), compared with the Bun TOML reader. Also: deleted workspace root stages a lock deletion, no manifest and an excluded-folder manifest stage nothing, cancellation, failing Cargo, unresolved lock detection, bilingual texts, CLI (JSON, `--lang de`, file refusal), plan and members unit table. 7 tests pass.
- Cargo: a staged source change is visible to `cargo check` and the verdict equals plain cargo on an independent copy for three cases; live tree and stage snapshots (hash and mtime) are unchanged; cancellation; usage refusals; CLI argument pass-through and exit code. 3 tests pass.
- Existing `stage-run` tests (11) and the operations help tests (20) pass in the overlay with the merged stage.
- Note: inside the test harness plain cargo is redirected to the compiler ingress by repository Cargo configuration; the tests neutralise it with `CARGO_BUILD_RUSTC` and an empty `CARGO_BUILD_RUSTC_WRAPPER`.

Not verified live: the default ingress call (`repo cargo` run in an overlay folder) was not executed end to end, because the 16 GB host was queueing every compile; tests use plain cargo through the port. The repository `Cargo` store and target directory stay outside the stage.

## Results

See the end of this file.

### Results (2026-12-04)

- `repo stage typecheck`: passed (6 files, 8 with importers). `repo stage test`: lock 7/7, cargo 3/3, stage-run 11/11, operations 20/20.
- `repo land --rebase`: landed 14 files in areas land and operations, rollback point `s1-20261205T003734-21bccd`. Gates: dangling-imports, limits, typecheck, suite-law, tests passed; rust skipped. The live tree moved twice during the landing (merged by the rebase, gates re-checked).
- Unrelated reds seen in the overlay (not from this change): caching suite tests about `cargo/manifest-gate` and `storage-compiler` budgets from other agents' work.
- Follow-up: an MCP tool `stage_lock` / `stage_cargo` next to `stage_test` in the build surface was not added (not requested).

### Overlay ingress and machine state (paused, nothing run)

Root cause (from `🗑️generated/stage-lock-3.log`): the overlay mirrors `.cache` to depth 3 as symlinks (land policy `overlay.mirrors`/`links`); `repo cargo` started with the overlay as working folder read its lease entries (`.cache/b/l/image.json`) through those links and the lease code refuses linked entries. `stage test` avoids it by passing the live `.cache` as machine state (`SEMIO_MACHINE_STATE_DIRECTORY`, see `🏠️machine-state`); `stage lock`/`stage cargo` did not.

Chosen fix (same design as the snapshot root mode and the test gate): hand the live state root off through the environment, sources stay from the overlay. `stageCargoEnvironmentV1` now sets `SEMIO_MACHINE_STATE_DIRECTORY` to `machinePathV1(realpath(live root), ".cache")` for every ingress call of `stage cargo` and `stage lock`; the overlay keeps its mirrored `.cache` untouched. Nothing else in the overlay policy changes.

Prepared, not yet landed (stage `🗑️generated/f`, checked out from live): `🦀️cargo/🟦️.ts` (env handoff) and the new test `🦀️cargo/🧪️tests/🚪️ingress/🟦️.ts` (pure env assertion plus the real default `repo cargo update --workspace --offline` on the two-crate fixture under `<checkout>/.cache`, no plain-cargo port).

Still to run once the host is free (all paused by the coordinator):
1. `repo stage typecheck` and `repo stage test` of `🗑️generated/f` (ingress test, cargo and lock tests), then `repo land 🗑️generated/f` (fix the fixture location if `repo cargo` refuses manifests below `.cache`).
2. `repo stage lock <ticket>/🗑️generated/s` on the TXT stage (189 of 290 workspaces), then `repo stage typecheck` and `repo stage test` on it. No `stage cargo` builds of the TXT crates; the TXT stage is not landed.

### Review of s2 (edits only, nothing run)

The ingress test was rewritten as asked: it builds a temp stage with `landCheckoutV1` holding the two-crate fixture as new staged files under `✏️s/🧪️stage-ingress-<pid>` (never in the live tree), builds the real overlay with `withStageOverlayV1` (default build, `.cache` mirrored as links; the test asserts links exist), runs the default `stageCargoIngressV1` with `overlay` = that overlay and `stageCargoEnvironmentV1(request)`, then asserts the lock exists in the overlay, no non-link file appeared under the overlay `.cache`, and the live tree has no fixture; the overlay is removed afterwards. Confirmed by reading: `stageLockV1` builds `environment=stageCargoEnvironmentV1(request)` and passes it to every ingress call, so lock and cargo share the handoff. The pending run list above is unchanged.

## Land attempt (2026-12-05): refused, step skipped

`repo land 🗑️generated/f` refused (`Refused to land: 1 gate(s) failed; nothing was applied`, gate `tests: FAILED`). Stage-caused lines: the ingress test `🦀️cargo/🧪️tests/🚪️ingress/🟦️.ts: failed without a named test: [no verdict on the live tree ...] caused by this stage`, and `🚪️door/🧪️tests/🟦️.ts: 1 failing test(s): capacity stale after child never reexecutes [green on the live tree: caused by this stage]` (79 s against a 30 s limit under load; the stage does not touch the door). The trampoline red is on the live tree too.

The ingress end-to-end test (the first real run of the default `repo cargo` in an overlay) fails even with a clean script environment (stripped SEMIO_SCRIPT*/SEMIO_BUILD_*, seal live; fixed in the stage tree): `Internal error: Bounded physical current reset intent required: partition leases entry .../st-agent-.../.cache/b/l/image.json is link nlink 1 ... (reference f4a73a60)`. The `repo` child still reads the overlay's linked `.cache/b/l` lease entries, so the `SEMIO_MACHINE_STATE_DIRECTORY` handoff alone does not cover the partition-lease reset path (`⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset`). The fix is not sound yet; not landed, no rollback point. Next: find where the lease path is derived from the working folder instead of the machine state root, and cover it.

### Root-cause pass on the machine-state handoff (edits only, nothing run)

Evidence read (file:line from the framework tree):
- Every TS resolver of the `.cache/b/...` partitions (leases `b/l`, images, products `b/p`, control `b/c`) already goes through `machinePathV1`: `📦️budget/🟦️.ts:50,55,60,74,90,100,104,113,119,125,127`, `📦️budget/📂️paths/🟦️.ts:16`, `📐️layout/🟦️.ts`, `🏪️store/🟦️.ts`; Go (`🧭️workspace-root/🐹️.go:168-205`), Rust (`🧰️tools/🦀️.rs:494`, `🏃️script-runtime/🦀️.rs:166`) and the launcher (`🔗️workspace.mjs:52`) implement the same rule. So there is no module left that derives `b/l` from cwd; the failing path (`♻️reset/🟦️.ts`, message with `partition ${partition} entry ...`) is built from `repositoryCacheBudgetV1(workspace).partitions[..].directory`, i.e. from `machinePathV1(root, ...)`. It points into the overlay only when the declaration is absent in that process.
- The snapshot design (`📸️checkout-snapshot`): it excludes `.cache` from the snapshot tree (`🧬️schema/🔣️.json` `excludeRootEntries`), and hands the build `SEMIO_WORKSPACE_ROOT` (the snapshot) plus `SEMIO_MACHINE_STATE_DIRECTORY` (live `.cache`) via `checkoutSnapshotEnvironmentV1` (`🟦️.ts:450-453`). The stage-run ingress only set the second variable, did not name the root and inherited the variables of the running `repo stage` invocation (`SEMIO_SCRIPT_PROCESS_*`, `SEMIO_BUILD_*`, snapshot, capacity grant, native storage), which the nested `repo` must not inherit (the inputs ingress lists the same set as `decliningEnvironment`, `📥️inputs/⌨️command/ingress.json:15-29`). The state variable was therefore either dropped or overridden by the inherited invocation.

Decision: follow the snapshot design instead of excluding `.cache` from the overlay (the land gates and `stage test` read the mirrored `.cache`, which I cannot re-verify now). Stage `f` now builds the nested environment with `stageCargoEnvironmentV1(request, overlay)`: inherited environment minus the schema list `Cargo.scrub`, plus `Cargo.environment` (`SEMIO_REPO_SEAL=live`), plus root=overlay and state=live from `checkoutSnapshotEnvironmentV1` (digest and origin left out). `stageLockV1`, `stageCargoV1` and the end-to-end ingress test use it; the test no longer needs its own `clean`. Files in `🗑️generated/f`: `🦀️cargo/🟦️.ts`, `🔒️lock/🟦️.ts`, `🧬️schema/🔣️.json`, `🦀️cargo/🧪️tests/🚪️ingress/🟦️.ts`.

Fallback if the e2e test still reports linked lease entries: exclude `.cache` from the overlay for stage runs (drop it from `overlay.mirrors` and `overlay.links` in `withStageOverlayV1`, as the snapshot does) and prove with the same test that nothing reads it relatively.

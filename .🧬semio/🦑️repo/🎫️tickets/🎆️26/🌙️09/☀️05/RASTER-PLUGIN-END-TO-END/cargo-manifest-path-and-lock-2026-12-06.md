# Cargo manifest path, preparation storage and stale lock check (2026-12-06)

## A. Root causes

1. `repo cargo ... --manifest-path <rel|abs>`: the front door runs in the command's source snapshot (`~/.l/<id>/s/repo-N`), rewrites manifests into it and passes `process.cwd()` (snapshot) with the live `workspace` root to `prepareCargoWorkspaceInvocation`. `cargoWorkspacePreparationInvocationV1` then did `relative(liveRoot, resolve(snapshotCwd, manifest))`, giving `../../.l/...`, which `physicalPlan` refuses ("Cargo workspace path escapes repository"). Relative and absolute paths both ended up under the snapshot, so both failed.
   Fix: `cargoInvocationRebasedV1(args, cwd, sourceRoot, root)` (new, `🗂️workspaces/🦀️cargo/🟦️.ts`) rebases cwd and every `--manifest-path` (separate or `=`; not after `--`) from the snapshot onto the live owner root. The launcher applies it right before preparation, with `readNativeCallerAuthorityV1(invocation.capabilities).sourceRoot`.
2. `Preparation queue and executable belong to repository admission`: the launcher built its preparation storage with `repositoryCargoPreparationStorageV1(workspace)`, so `program` pointed at the live code root, while the child compares with the declaration derived from `authority.codeRoot` (the snapshot). Fix: pass `authority.codeRoot` as second argument in the launcher.
3. `repo limits` lock check (the "stale" lock): Cargo never locks dev-dependencies, disabled optional dependencies or unused packages of non-member path packages. `lockCheckV1` recursed into path dependencies and demanded all of them, so no Cargo-generated lock could pass. Fix: `dependency` and `member` findings are only raised for workspace members (TS `🔒️lock/🟦️.ts` and Rust mirror `🔒️lock/🦀️.rs`); `stale`, `version`, `requirement` still apply to everyone.

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts` (new `cargoInvocationRebasedV1`)
- `.../🏃️process/🦀️cargo/🚪️launcher/🟦️.ts` (rebase before preparation; storage code root)
- `.../⚡️caching/📦️artifacts/🏗️native-build/🧪️tests/🧊️caller-source/🟦️.ts` + new `🔣️.json` fixture (rebase cases)
- `.../🏗️build/🚧️limits/🔒️lock/🟦️.ts`, `🦀️.rs`; fixture `🧪️tests/🧫️fixtures/🔣️.json` (2 new worlds: non-member not demanded, member still demanded)
- Locks: raster, `🧰️framework/Cargo.lock` regenerated; root `Cargo.lock` unchanged (already consistent). Root `Cargo.toml`: removed a duplicated `native-producer` member (limits `member-duplicate`).
- Backups of the old locks: `🗑️generated/Cargo.lock.{raster,framework,root}.old`.

## Verification
- `repo test-file` caller-source: 9 pass (incl. fixture-driven rebase cases); limits lock test: 3 pass with the new worlds.
- Lock regeneration used the registered cargo with the compiler wrappers disabled (`cargo metadata --offline`, the same as the repo's own preparation environment): only additions. Raster: `+semio-s-artifact-stdio-json-io`, `-semio-s-artifact-stdio-json-tests` (no longer referenced; cargo drops it); framework: `+semio-framework-io-ordered-json`; no version changes.
- Live lock check (`lockCheckV1` through a temporary test, since removed) on raster, root and framework: clean after the fixes.
- NOT verified end to end: `repo cargo` and `repo limits` run pinned tool code ("Tool code pinned ... edits by others do not reach it", door script 140e7911d4a3), so they still show the old behaviour until the tool pin is refreshed. Then re-run `repo cargo ... metadata --manifest-path ...` and the `test -p ... mounted_example_switch` command.

## Follow-up: preparation roots under a command snapshot (after `SEMIO_REPO_SEAL=promote repo graph`)
Promotion made the edits reach `repo cargo`. The manifest-path escape and the storage mismatch were gone; the next errors were all the same class: the preparation child and the observer run from the snapshot (`~/.l/.../repo-N`), while owner recipes run from the live workspace, so the two report different "source roots".
1. `🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts` `admitCargoPreparationObservationV1` (non-bridge): a row's defining root is accepted when it equals the observer's module root or the workspace root the row was prepared in (bridge case unchanged and strict).
2. `🗂️workspaces/🦀️cargo/🟦️.ts`: the recipe binding check accepts the recipe's root when it is the workspace root, and new `cargoPreparationProgramRebasedV1` moves the program child's inputs (snapshot paths) onto the recipe's root (deduplicated) before the `current`/merged observations, so one row never mixes two roots.
3. `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🧩️composition/🔗️conversions/📜️script.ts`: compared `SEMIO_WORKSPACE_ROOT` (live) with `authority.repositoryRoot` (snapshot); it now uses `authority.originalRoot`.
Result of `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-raster-raster-editor-mounted-tests mounted_example_switch`: preparation now completes (no custody/recipe errors) and the command reaches compile admission; at the time of writing it waits for memory behind another build (`capacity ... waiting 1100 s`), so the test outcome is not yet known (output: scratchpad `t10.out`).

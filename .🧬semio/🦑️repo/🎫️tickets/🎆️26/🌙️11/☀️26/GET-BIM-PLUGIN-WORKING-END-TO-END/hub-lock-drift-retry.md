# Hub lock drift retry in the component build

## Cause
The crash log (dec4-native-desktop-21.log) shows a warm retry after a running-source digest mismatch. That retry re-observes the `--unit-graph` with `--locked` against the live hub workspace. By then a peer had edited a hub manifest, so cargo refused with `cannot update the lock file ... because --locked`. The lock refresh (`ensureCargoLockCurrentV1`) only ran once at pass start (log lines 16096/25472).

`classifyCargoGraphObservationFailureV1` already turned that failure into a typed `ConcurrentEditErrorV1`, but nothing in the in-process component path restarted or refreshed. The error escaped the pass and the process died. The root workspace is not affected because it pins a sealed `Cargo.lock` (`withCargoResolverLockV1`).

## Fix
- `native-build/component-pass/failure-churn/🟦️.ts`: new `cargoGraphLockDriftV1` (a classified concurrent edit whose cause is a stale-lock failure) and `observeCargoGraphSettlingLockV1` (observe, settle the lock through the owner, observe again, bounded by `maximumLockRefreshes`).
- `failure-churn/🔣️.json`: `maximumLockRefreshes: 3`.
- `component-pass/🟦️.ts`: the old `readUnitGraph` is now `readUnitGraphOnce`. A new `readUnitGraph` wraps it and settles via the same `ensureCargoLockCurrentV1` owner as the start-of-pass refresh (`force:true`, same lock custody). Compiled units and the held plan are kept because only the graph read repeats.
- A sealed snapshot (`originCwd` differs from `cwd`, immutable custody) gets 0 refreshes, so drift there still surfaces as the typed concurrent edit and the snapshot retry applies. This matches the root-workspace behaviour.
- After the bound is exhausted, or for any other graph failure, the original error is thrown unchanged.

## Tests
`failure-churn/🧪️tests/🟦️.ts`: "a stale hub lock observed mid-run is settled by its owner and the graph is observed again, bounded" uses the existing `graphObservations` fixture. It checks the recovery after 2 settles, the exhausted bound, bound 0 (immutable) and an unrelated failure passing through untouched. Run with `repo tools exec --light bun -- test <abs path> -t stale`: 4 pass, 0 fail. No cargo, no playground run.

## Not covered
The build-time `cargo build --locked` of each compile pass is not retried here. It is guarded by the start-of-pass refresh, and a drift during compilation still goes through the typed concurrent-edit path.

## Follow-up: the exact failing spawn
The `Command failed: cargo build --locked ... -p semio-hub-bim-component --lib --target wasm32-wasip2 ...` line ends in `-Z unstable-options --unit-graph` (log line 28106). It is therefore the `exec` of `readUnitGraphOnce` (component-pass `🟦️.ts`, Node child_process `new Error(message)`, code 101), not the compile child. The graph-read retry above covers it for live sources.

For the compile child itself, added `recompileSettlingCargoLockV1` (failure-churn): when a finished compile pass has a non-zero exit and its stderr tail is a stale-lock failure, the lock owner (`ensureCargoLockCurrentV1`, shared `settleHubLock` helper) settles it and the pass is compiled again, bounded by `maximumLockRefreshes` (3). Cargo reuses the units already compiled in the target directory. It wraps `compile` inside `runCargoPassAttemptsV1`. Sealed snapshots (`originCwd` differs from `cwd`) use bound 0.

Test: "a compile pass that fails on a stale hub lock is recompiled after the owner settles it, bounded" uses the `graphObservations` stale-lock fixture row (recovery after 2 settles, exhausted bound, bound 0, unrelated failure). Light run `-t stale`: 5 pass, 0 fail.

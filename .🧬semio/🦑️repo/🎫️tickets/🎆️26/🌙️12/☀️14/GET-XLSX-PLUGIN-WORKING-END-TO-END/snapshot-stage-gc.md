# Snapshot stage garbage collection

## Root cause
- Stages (`st-<lane>-<6 hex>` plus `.lock`, `.sync.json`, `.real`) are created by `repo stage ...` (`🚉️land/🎭️stage-run`, Rust `overlay.rs`) below the overlay base of a checkout. On macOS that base is the overlay volume: `~/.lv/o/<4 hex>/` (`💽️volume`, marker `.semio-overlay-volume`, checkout record `<4 hex>.checkout`).
- The ledger area `source-snapshots` declares `root: host`, and `host` resolved to the fixed `~/.l`. On this host the data lives in `~/.lv/o`, so `repo cache status` found no directory (`present: false`) and `repo cache gc` listed nothing there.
- Even for the right directory, the collector only knew whole `<4 hex>` units guarded by lane leases (`s/*.lock/owner`); stage writer locks (flock files `st-*.lock`) were invisible to it, and stages were never units of their own, so no stage was ever evicted or budgeted. No agent-session hook released them either.

## Fix
- `💽️volume`: new read-only `landOverlayBasesRootOfHomeV1` (volume ready, never creates, mounts or marks).
- Ledger: `cacheRootDirectoryV1(..., "host", host?)` resolves `host` to `~/.lv/o` while the volume is ready, else `~/.l`; area pattern now `^[0-9a-f]{4}(\.checkout)?$`, `.snapshot-leases` is ignored, new `collect.stages: true` (schema, type, policy) on `source-snapshots`.
- New `🧹️cache-gc/🪣️stage-sweep` module: stage naming, `cacheStageLockHeldV1` (real flock probe through the physical-lock backend), live-owner labels from the agent-session registry, `cacheStageHolderV1`, `stageBudgetBytesV1`, sidecar removal, `releaseSessionStagesV1`.
- Runner: for an area with `stages`, every stage becomes a unit of the extra target `source-snapshots:stages` (budget = area budget minus the other bytes of the folder, same unused age and quiet time as the area). A stage is held by a held writer lock or a not-gone agent session; the existing planner then evicts unheld quiet stages (older than the unused age, or oldest first while over budget). Sidecars are deleted with the folder; size records of the area include the stages. `cacheSnapshotHolderV1` now also holds a whole checkout folder while any stage lock inside is held; a `<4 hex>.checkout` record is kept while its folder exists. New ports `hostRoot`, `stageLockHeld`, `stageOwners` for tests.
- Session end hook: `agentSessionReclaimV1` (used by `repo session close` and the dead-session collector) now also releases the session's free stages; a held stage keeps the session open (`kept > 0`).
- Limit: a stage lane is cut to 16 characters, so owner matching uses the lane label equal to the session id, agent id or cargo lane. A stage whose lane matches no session is protected only by its lock and the quiet time (10 min), then collected.

## Follow-up: typecheck, delegate refusal, final counts
- `mcp__repo__typecheck` could not start (waited 2818 s for 4 GiB free memory behind cargo jobs). Typechecked natively instead: `node_modules/.bin/tsc` with the root tsconfig and the 7 changed source files. Fixed 4 errors of mine (`Dirent[]` typing in the runner, three type slips in the stage-sweep test); the remaining errors are in files I did not touch (host-capacity decision, shared-worktree).
- Root fix of `a delegated reclaim refusal is structured...`: `collectCacheV1` now catches a throwing `ports.delegate` per deferred area (abort still propagates), records `{target: area id, name: owner, message}` in `failed`, notes the area as managed, and continues with the other owners, so the command exits 1 with a structured report.
- Final counts (bun test, one file each): cache-gc 31 pass / 0 fail; stage-sweep 8 pass / 0 fail; snapshot-guard 2 pass / 0 fail; ledger 16 pass / 0 fail; agent-sessions command 9 pass / 0 fail.
- The real-volume test in `💽️volume` still fails with EACCES in this sandbox (not run in the counts above, environmental).

## Tests
- stage-sweep suite (8 tests) with language-agnostic fixture (8 decision cases) checked against an independent Python oracle; real flock probe, name parsing, session reclaim hook, host-root resolution, and a full non-dry `collectCacheV1` run on a temp host root.
- Updated the snapshot-guard test.

## Changed files
Under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/` unless noted:
- `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🟦️.ts`
- `⚡️caching/💾️storage/🧾️ledger/🟦️.ts`, `🔣️policy.json`, `🧬️schema/🔣️.json`
- `🏗️build/🧹️cache-gc/🏃️runner/🟦️.ts` (host root port, stage targets, stage lock guard, record guard, delegate refusal)
- `🏗️build/🧹️cache-gc/🪣️stage-sweep/🟦️.ts` (new), `🧪️tests/🟦️.ts`, `🧪️tests/🐍️oracle.py`, `🧪️tests/🧫️fixtures/🔣️.json` (new)
- `🏗️build/🧹️cache-gc/🧪️tests/🛡️snapshot-guard/🟦️.ts`
- `🏗️build/🪪️agent-sessions/🟦️.ts`
- ticket: `snapshot-stage-gc.md`

# 🧾 Native Gate Census 2026-12-04

Read-only audit. No builds, no source edits, no deletions, no state-changing git commands.

`G` = `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated`

Source mtimes (today):
- `✏️s/🔌️plugins/🏭️process`: newest file 2026-12-04 17:30:41 (Cargo.lock files), 68 files changed since 2026-12-03 00:00.
- `🌎️hub/🧩️compositions/🏭️process`: newest 2026-12-04 19:12:42 (Cargo.toml, registration test).
- `🌎️hub/🧩️compositions/🎪️demonstrator`: newest 2026-12-04 19:12:42.

Important: no `acc-*-status.txt` file exists for any ts or rust gate. Every `acc-*-status.txt` file is hub or browser only (`V=full-d1204-*`). The gate verdicts below come from the per-gate logs, receipts and the full-feature report.

| Gate | Last status | Date / time (local) | Source identity | Evidence file | Stale vs today's changes? | Rerun? |
|---|---|---|---|---|---|---|
| ts:process-js:test | Partial pass only: 5 authored test files, 15 tests, 48 assertions. Full gate never completed. Latest run is queued and retrying after an in-flight edit. | Partial pass 2026-12-04 01:37 CET. Latest log 21:35. | Live checkout at 01:37 (not recorded as a hash) | `full-feature-acceptance-2026-12-03.md` section "01:37 CET"; `G/process-package-test-2026-12-04.log` (no verdict) | Yes. Predates plugin (17:30) and hub (19:12) changes. | Yes |
| ts:typecheck | Eight-file gate: never passed. Strict Process typecheck exit 2 (TypeScript never ran). Scoped check of 3 fixtures (`tsconfig-process-fixture.json`) exit 0. | Exit 2 in an undated section between 02:10 and 03:54 CET. Scoped pass after 03:54 CET. | Held `f59ffa7ae365` (exit 2). Fixture check on live tree. | `full-feature-acceptance-2026-12-03.md` (exit 2 and scoped-pass paragraphs); `G/typecheck-generated-owner-laws-funded-d1204.status` = 0 is a different owner-law suite, not this gate | Yes | Yes |
| rust:bridge | FAILED (exit 1, 0 passed). Scheduler lost runner; 484 files changed on live tree. | 2026-12-04 14:27 | Snapshot `sha256:10b4686eadf2` | `G/full-d1204-native-bridge-catalog-recovery/bridge.json` and `bridge.log` | Yes | Yes |
| rust:ext-metal | Not verified. Only the locked dependency graph passed (ok:true). Test run still waiting in `door.capacity`. | Dependency graph 2026-12-04 20:54. Log 21:35. | Locked WASI graph | `G/full-d1204-wasi-viewer-v11-process-extension-metal-dependencies.json`; `G/native-complementary/metal.log` (no verdict) | Yes | Yes |
| rust:ext-wood | Not verified. Dependency graph ok. Last Cargo test status is the Dec 3 fleet record (status 2). | Graph 2026-12-04 20:54. Fleet status 2026-12-03 04:28. | Locked WASI graph | `G/full-d1204-wasi-viewer-v11-process-extension-wood-dependencies.json`; `G/full-d1203-fleet-wood.status` | Yes | Yes |
| rust:ext-robotic | Not verified. Dependency graph ok. Robotic component built and published (V4), but not a test verdict. Robotic descriptor fallback never settled. | Graph 2026-12-04 20:54. Fleet status 2026-12-03 03:50 (status 2). | Locked WASI graph; published V4 `bddb5f1f…` | `G/full-d1204-wasi-viewer-v11-process-extension-robotic-dependencies.json`; `G/full-d1203-fleet-robotic.status` | Yes | Yes |
| rust:ext-concrete | Not verified. Dependency graph ok. Last fleet status 2 (2026-12-03 04:28). | Graph 2026-12-04 20:54. | Locked WASI graph | `G/full-d1204-wasi-viewer-v11-process-extension-concrete-dependencies.json`; `G/full-d1203-fleet-concrete.status` | Yes | Yes |
| rust:catalog-json-oracle | FAILED (exit 1, 0 passed). Scheduler lost runner, shared run ended without result. Later run still waiting at 21:35. | 2026-12-04 07:18 (native-complementary); 2026-12-04 21:35 (waiting) | Snapshot `sha256:ea3423cf6a2c` | `G/native-complementary/catalog.json`; `G/full-d1204-native-bridge-catalog-recovery/catalog.log` | Yes | Yes |
| rust:shared-typed-operations | FAILED (exit 1, 0 passed). Log is empty. | 2026-12-04 10:09 | Snapshot `sha256:98c71af17b50` | `G/native-complementary/typed-operations.json`; `typed-operations.log` | Yes | Yes |
| rust:process3d | No verdict. Workspace run exit 1 on runner loss, then re-queued. Dev graph log empty. | Workspace status 1 about 01:31 CET 2026-12-04. Queue still waiting 21:35. | Held `b3b4b270d9bc` (failed run) | `G/full-process3d-workspace-recovery-2026-12-04/tool.log`; `G/dev-process3d-2026-12-04.log` (0 bytes at 21:48) | Yes | Yes |
| rust:hub | FAILED (exit 1, 0 passed). Scheduler lost runner. Earlier 360-min hub deadline failure (status 1). | 2026-12-04 19:26 (native hub-apps); 2026-12-03 20:49 CET (360-min deadline) | Snapshot `sha256:a42be78d9915` | `G/native-complementary/hub-apps.json` and `hub-apps.log`; `full-feature-acceptance-2026-12-03.md` ("20:49:58 CET" entry) | Yes | Yes |
| rust:hub-descriptor | PASS on captured snapshot. Cargo exit 0, exactly one `descriptor_is_fresh`, `ok. 1 passed`. Original parser recorded `valid:false`, namedTests 0 (parser missed the scheduler interleaving). Re-verification says valid:true. | Test ran until 2026-12-04 16:06 (status.json). Snapshot sealed 08:30. | Sealed snapshot `a782b83a18f3` | `G/process-descriptor-current-d1204-recapture/tool.log`, `status.json`; `G/descriptor-freshness-reverified-2026-12-04.md` (in ticket root) | Yes. Snapshot predates 17:30 and 19:12 changes. | Yes |
| rust:demonstrator-descriptor | FAILED (exit 101). Committed descriptor differs from assembled, so it is stale. | 2026-12-04 21:31 | Sealed snapshot `4eba2fdb81b9` | `G/demonstrator-descriptor-current-d1204-retry/tool.log` (panic line 156759) and `status.json` | Yes (snapshot predates 19:12 demonstrator changes) | Yes |
| Native Viewer 21-law test | No green verdict. Last run 19 pass, 2 fail on `d9e411b93703` (cancellation law and 660-unit law). Repaired run interrupted (`KeyboardInterrupt`) at 21:35. Doc counts differ: 12, 13 and 21 laws. | 2026-12-04 21:35 (interrupted); earlier 2026-12-03 evening | Held `d9e411b93703` (inconsistent whole-tree receipt); compared with browser cut `9ebbc867698e` (six differing contents) | `G/full-d1204-wasi-viewer-v11-controller.status`; `G/full-d1204-cold-viewer-v11-report.json`; `full-feature-acceptance-2026-12-03.md`; `v11-native-viewer-source-comparison-2026-12-04.md` | Yes. Six authored contents differ from the browser cut, and the Process/viewer plugin changed at 17:30. | Yes |
| Native Hub | FAILED (see rust:hub). No passing native Hub run exists in the window. | 2026-12-04 19:26 | `a42be78d9915` | see rust:hub | Yes | Yes |

## Summary for rerun

Rerun all of these on the current tree (after 19:12 today):

1. ts:process-js:test
2. ts:typecheck (all eight files, not the scoped fixture subset)
3. rust:bridge
4. rust:ext-metal, rust:ext-wood, rust:ext-robotic, rust:ext-concrete
5. rust:catalog-json-oracle
6. rust:shared-typed-operations
7. rust:process3d
8. rust:hub and native Hub
9. rust:hub-descriptor (the 08:30 snapshot is stale)
10. rust:demonstrator-descriptor (latest run failed)
11. Native Viewer 21-law test

Only the Process descriptor (rust:hub-descriptor) has a recent passing run, and it is stale. Nothing is green on the current source.

## Notes

- `full-d1203-*` fleet status files (2026-12-03) are stale and do not represent current gate results.
- `acc-full-d1204-*-hub-*` files (2026-12-04 14:41 and 09:18) cover the browser hub publication only (`served-is-built`, dev server 6022). They are not native Hub verdicts.
- The `descriptor-freshness-reverified-2026-12-04.md` note and `process-descriptor-current-d1204-recapture/status.json` disagree (`valid:true` vs `valid:false`). The status file is the original parser outcome and was kept on purpose.

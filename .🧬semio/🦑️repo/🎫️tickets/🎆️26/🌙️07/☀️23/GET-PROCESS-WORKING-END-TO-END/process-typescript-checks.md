# Process TypeScript checks

Logs under `🗑️generated/` of this ticket. Bun: `.cache/b/t/m/bun/90987a.../bun`.

| check | command | result | notes |
|---|---|---|---|
| process-js `test` target via graph | MCP `run @semio-tech/process-js:test` (3 tries, one with exclude_dependencies) | FAIL (exit 1), infrastructure | Run 1: graph service silent after 1h57m. Runs 2 and 3: `BUILD_SOURCE_UNPARSEABLE ENOENT .../norm/🗿️artifacts/🏛️en1992/.../🔬️probe-a/📦️packages/🦀️rust/Cargo.toml (imported by process-js 📋️project.json)`. That is a stale `probe-a` entry in `🏛️en1992/Cargo.lock` (line 8831); the directory no longer exists and the lock file belongs to another worker. The script's steps were therefore run directly (next rows). |
| dev-route | MCP `test_file` `🧭️dev-route/🟦️.ts` | PASS (3 pass, 0 fail) | exit 0 |
| bridge-hub-fixtures | MCP `test_file`, then bun test | PASS (5 pass, 0 fail) after fix | Initially 4 pass / 1 fail (stale `OriginalVcsApp<` count). |
| the two process3d example tests (runtimeSourceEntries) | bun test on the 4 absolute paths (dev-route, bridge-hub-fixtures, demo-session example, demo example) | PASS: 10 pass, 0 fail, 34 expects, exit 0 | `🗑️generated/process-js-bun-test.log` |
| typescript-package-commands | `checkRetainedRoutes(pluginRoot)` run through bun (`🗑️generated/retained.ts`); file itself is a runner with 0 tests | PASS after fix, exit 0 | "validated Process3d retained routes; routes=34; migrated=34; bounded=27; fileImport=1; resumable=6; batchOnly=0; scanThenMonolith=0". All hostile-mutation cases still reject. |
| typecheck | MCP `typecheck` on turn-settle, turn-dispatch, typescript-package-commands, dev-route, bridge-hub-fixtures, bridge `📜️script.ts`, then again on the edited files and settle-continuations | PASS (0 errors, 0 drift), exit 0 | 6 files, then 3 files. |
| settle-continuations law | vitest with explicit `SEMIO_VITEST_POLICY`, react package config, `SEMIO_TEST_LEVEL=long`, `--testNamePattern 'submitPluginTurn \(TurnScheduler-backed'` | PASS after fix: 42 pass, 109 skipped (name filter), 0 fail, exit 0 | First run: 41 pass, 1 fail ("the running call is not queued"). The `settle-continuations-check` MCP run failed with exit 1 after 18m51s (the vitest output was truncated); a rerun by direct vitest reproduced the failure. |
| plugin-runtime-suite (full) | same vitest invocation without name filter | PASS: 151 passed, 0 failed, exit 0 | Under `bun test` the suite cannot run (`expect.soft` is vitest-only) and via MCP `test_file` it hit the 420 s deadline. It is a vitest suite. |
| lint | `repo tools list`, `repo --help`, project targets | N/A | No lint tool or target is registered (only `.prettierrc.json` exists). process-js declares only a `test` target. |
| hub composition project targets | `🌎️hub/🧩️compositions/🏭️process/📦️packages/🦀️rust/📋️project.json` | lists only `test` | No build was started. |

## Fixes
1. `✏️s/🔌️plugins/🏭️process/🧪️tests/🔬️bridge-hub-fixtures/🟦️.ts`: `OriginalVcsApp<` now lives in `🌎️hub/🧩️compositions/🏭️process/🗃️apps/{✏️process-editor,👁️process-viewer}/🦀️.rs`, so the test asserts one occurrence in each file instead of 2 in the hub `🦀️.rs`.
2. `✏️s/🔌️plugins/🏭️process/🧪️tests/🔬️typescript-package-commands/🟦️.ts` and fixture `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🧪️tests/🧫️fixtures/⚖️retained-route-laws/🔣️.json`: the document preparation moved into the shared `process3d_document_preparation_factory()` (host envelope module `🔨️modules/🏠️host/🧰️owned/📏️envelope/🦀️.rs`). The oracle now includes that file (new fixture field `documentEnvelopeSource`). It asserts the factory, its `ColdPreparationBounds { maximum_bytes: PROCESS3D_DOCUMENT_MAXIMUM_BYTES` bound, the editor-impl use of the factory and the grant constant. The stale struct and grant-gate clauses and the cancel count (2 to 1) were dropped, and the two hostile mutations were retargeted to the new text.
3. `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔂️settle-continuations/🟦️.tsx`: the law read `commandIngressQueuedV1` before the scheduler's microtask pump had started the running call (`pendingCount` is the mailbox length). A `setTimeout(0)` tick was added before the "running call is not queued" assertion.

## Remaining
- The process-js `test` target could not run through the graph because of the stale `probe-a` lock entry (not owned here) and graph-service slowness. The equivalent steps passed directly. Rerun `repo run @semio-tech/process-js:test` once `🏛️en1992/Cargo.lock` is regenerated.
- The browser dev-route boot test was not needed here (dev-route passes its 3 tests).
- Disk was low (about 6.8 GiB free) during the runs.

# GIS TypeScript tests and non-cargo gates (2026-11-29)

No cargo was run. Scripts: `🗑️generated/ts-gates-run1.sh`, `ts-gates-seq.sh`. Logs of the last run only in the scratchpad.

## 1. `repo test-file` over 87 GIS test files (576 s, fleet-offloaded)

| Scope | Result |
|---|---|
| gis plugin tree, hub gis composition, hub gis tests, gismap-* composition tests (inference panel under vitest) | 77 passed |
| 10 failed: 9 under `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/` and `🌎️hub/🧩️compositions/🌍️gis/🧪️tests/🤝️hub-edit-durability` | not test cases: gate scripts that need prerequisites (see below) |

Failure causes (all prerequisites, none a GIS defect):
- `agent-reply`, `live-agent-loop`: no live dev shell (6197 / 6080).
- `inference-quartet`, `security`, `untrusted-content`, `plugin-coverage`: `semio-os-mcp` binary missing (`mcp-build`, cargo lane).
- `gis-inference-bridge`: `.🧾️store/mcp-build.json` missing (`mcp-build`, cargo lane).
- `user-path`: `OS_MCP_HUB_EMAIL` unset; `hub-agent-participant`: no hub on 8787.
- `hub-edit-durability`: refuses live repo store by design; runs only via its project target (needs Rust binaries).
These run only through `repo run` targets (`@semio-tech/s-gis-services-native:*`, `@semio-tech/gis-plugin:hub-edit-durability-check`) after the cargo lane built binaries.

## 2. Typecheck
`repo typecheck --no-importers` on the same 87 files: passed (0 errors in the files, 19 elsewhere not counted, 155 s).

## 3. Project targets and gates (all blocked by the graph planner, not by tests)

| Target | Result | Cause |
|---|---|---|
| run-many test: gis-js, gis-gismap-js, gis-gisterrain, gis-plugin | NOT RUN (rc 75, then 1) | planner/graph service |
| s-gis-services-native: user-path-check, security-check | NOT RUN (rc 75, 1) | same; also need `semio-os-mcp` from the cargo lane |
| os-hub: component-codec-check, gis-map-proposal-process-check, trusted-stdio-gis-bundle-process-check, trusted-stdio-gis-bundle-browser-check | NOT RUN (rc 1) | same |
| gis-plugin typecheck / user-path / security | not declared | project has no such targets (use `repo typecheck`) |

Why gismap-js "failed attempt 1": `single-gis-gismap-js-2.log` shows no test failure; the process was SIGTERM-cancelled after ~3 h of graph-slice reading ("Original Script process terminated"). Its tests all pass file by file in section 1.

Graph blockers seen this session:
1. Fixed: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️produced-outputs/📖️texts/🟦️.ts` imported `../`x7 instead of x8 to `🔨️modules/🏃️process/.../📖️catalog` and `.../🚨️error` (module not found, graph unreadable). Another agent's fresh file; two relative imports corrected.
2. Open (not mine): the graph service restarts continuously because repo tooling code changes under it ("code changed while the service started", 2-3 implementations, EPIPE on service start).
3. Open: `retireBuildGraphOptionalGroupsHeadroomV1` -> `closureProof/recheck/physicalRow` in `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🟦️.ts:32` does `lstatSync` on a cache file that a concurrent gc removed (ENOENT, reference ae6eb3d8); should treat ENOENT as already retired.
4. Cargo-lane list (skipped): native-build, mcp-build, wasm, native-codec-check, and everything needing their outputs.

Changed source: the one texts file above.

## Follow-up (coordinator task)

### 1. Local `repo test-file` fallback holds a capacity grant (fixed)
Cause: the local run spawned `bun test` without a grant ("a test run bypasses the capacity gate"), so the host warden cancelled it under pressure.
Fix (schema-first, one gate per local child tree):
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`: new host-capacity operation `test-file` (fixed 768 MB, minimum 512 MB, batch).
- New `🔬️test-file/🛂️capacity/🟦️.ts`: `createTestFileCapacityV1` books a retained reservation of that operation through `withHostCapacityV1` (queues like other repo work, prints `[capacity] waiting/admitted` on stderr), sized from the suite's learned peak (`testFileBookingV1`: measured peak, clamped to minimum and to the machine's share, else declared), records the outcome to the estimate store; the grant environment reaches the child.
- `🔬️test-file/🏃️run/🟦️.ts`: new port `capacity`; every local route (suite, plain, vitest, oracle, provider) runs inside it, before the invocation deadline starts. `⌨️command/🟦️.ts` installs the real gate by default.
- Root cause 2 found while testing: the verdict channel variable (`SEMIO_TEST_FILE_RESULT`) leaked into test children, so a nested `repo test-file --json` wrote the parent's verdict file (3 existing tests failed with "Unexpected EOF" on a fleet worker). `🔬️test-file/🔣️.json` `childScrub` now includes it.
- Tests in `🔬️test-file/🧪️tests/🟦️.ts` (+ fixture `🧫️fixtures/🛂️grant/🟦️.ts`): grant held around the child and its environment reaches it, refused grant fails the row without running the child, booking law; scrub test extended. Result: 31 pass, 0 fail (`repo test-file`, fleet). Observed live: `[capacity] waiting ... admitted test-file: 1 job(s), 768 MB reserved` on a local fallback.

### 2. Closures suite
The `ae6eb3d8` crash was in `closureProof` -> `recheck` -> `physicalRow`, which the first edit (ENOENT during capture) did not cover: `closureProof(token,...)` ran outside the try. Now the call in `retireBuildGraphOptionalGroupsHeadroomV1` returns `partial` on ENOENT / "Closure reference ... changed" as well (`⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🟦️.ts`). Suite `closures/🧪️tests/🟦️.ts`: passed (storage-graph-processes, 274 s, no fail), also after this edit. No new test case: the vanish happens between capture and recheck, and the module has no injection point; a deterministic test would need a hook port (not added).

### 3. Gates after gis3d
`http://127.0.0.1:6083/` never answered 200 within the 33 min watch; the sequence was run anyway, results below.

Update (coordinator): my gate sequence was stopped because it started a competing graph plan while 6083 was not serving. It now starts only after 6083 answers 200 (bounded wait of 3 h, `gated.sh` in the scratchpad runs `🗑️generated/ts-gates-seq.sh`); state in `gated.state`. Gate results (test targets, s-gis-services-native checks, os-hub gates): NOT RUN yet.

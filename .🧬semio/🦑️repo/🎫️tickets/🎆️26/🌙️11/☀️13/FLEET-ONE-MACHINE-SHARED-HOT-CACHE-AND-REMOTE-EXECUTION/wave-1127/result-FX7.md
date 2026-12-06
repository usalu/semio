ready to land: FX7 (/Users/ueli/semio-wave-sp/1204/FX7/stage, 3 files, `after` LT2a, precheck OK, queued last)

# FX7 - Two live reds end and stop hiding the rows behind them

## 1. Sealed trampoline "kernel table" (stale expectation, not a kernel regression)
- Red on live: `error: graph-pinned`, `row` undefined. The test looked up one default-environment example per kernel kind in `⌨️command/🧭️selection/🔣️.json` `cases`. `graph-pinned` is selected only under a pinned graph environment (`SEMIO_BUILD_REUSE_GRAPH`, path, digest), so no default-environment example can exist (the routes schema defines `examples` as "under the default environment"). The kernel table itself is right: key set equals the schema, entry ends with the declared path, file exists.
- Fix (test only): the table rows are the default-environment `cases` plus the existing `pinnedQueries` of the selection test fixture (which already has an independent SQLite oracle); each row selects with its own environment.

## 2. Startup law (`🚪️door/🧪️tests/🚦️startup`)
- `help` red on live: group `routing` matched `process/routing/workspace`, the 25-line `findWorkspaceRoot` leaf the door imports on purpose (the static-closure test pins it). Fix: leaf exception for `🏠️workspace` plus a `workspace-leaf` row proving it loads nothing else (2 modules, 3000 bytes; measured 2 modules).
- `help` budget also stale (fixture last edited 11-22, door since grew by replica-agent, tee, workspace, ...): help, command-help, refusal, unknown-command re-measured 19 modules / 84.6 KB live, 89.4 KB with the JH1b+SI1c+LT2a chain; limits 16/74000 -> 21/97000 (~8% above chain).
- The law now judges every row (`judge` is pure, rows run through `allSettled`, one `expect(failures).toEqual([])` lists every violation of every row); new test proves one verdict carries heavy-group, module, byte and negative-control failures of different rows together.
- Closure test only passed from the repo root (esbuild metafile paths are cwd-relative): `absWorkingDir` set. Cargo-contract test pointed at the caller root, the lazy `createRequire` lives in `📥️caller/🎫️task`: path fixed (was red on live too).

## Before / after (one overlay ~/.l/3f08/boot-FX7, nice 15, transpiler cache off, direct bun --timeout 120000, pinned python 3.14.4; overlay = live, then JH1b+SI1c+LT2a+FX7; deleted)
- kernel table: live 0 pass 1 fail -> chain+FX7 1 pass.
- startup law: live 3 pass 2 fail (first failure `help`, later rows unseen) -> with FX7: 5 pass 1 fail; the 1 fail is now the full list below, never stopping at the first row.
- stage-restricted tsc (both test files + bun-test-matchers.d.ts): 0 errors in touched files.

## Newly visible reds on live (all hidden behind `help`; NOT fixed here, need their own lanes)
| row | modules (limit) | bytes (limit) | note |
|---|---|---|---|
| fleet-door | 306 (160) | 4.10 MB (2.0 MB) | reaches graph, caller, store-receipt, ... |
| bazel-status-leaf | 13 (5) | 55.0 KB (24 KB) | |
| leases-entry | 50 (36) | 534 KB (400 KB) | reaches routing linked-signal |
| capacity-entry | 324 (33) | 4.33 MB (316 KB) | reaches native-build, routing |
| test-file-entry | 1087 (24) | 12.25 MB (120 KB) | reaches graph, host-capacity workers |
| caller-entry | 56 (43) | 480 KB (430 KB) | |
| watchdog-leaf | 14 (3) | 77 KB (22 KB) | now imports identity, pid-existence, ancestry, language catalog |
Rows green with FX7 and the chain: the four help rows, workspace-leaf, session/claim/tools doors (LT2a), doctor-entry, sealed-mode-leaf, negative control.

## Finding for LT2 (real regression in queued LT2a)
`📸️snapshot/🚪️door/🟦️.ts` line 27 (`snapshotAdmitsFirstV1`) reads `doorPolicy.light.some(...)`; LT2a removes `light` from the door policy json. tsc on the chain: TS2339 there; at runtime every root command would throw. Stages SC1a and SC3s3 also touch that file; fix must derive the class from the catalogue (`needs==="light"`). Not staged here.

## Stage
FX7 (3 files, after LT2a): trampoline test, startup test ts, startup fixture json (both stacked on LT2a's trees where it touches them). No live file touched.

# Replica State And Trust Exports

Restored only `syncDirectoryV1` from published blob `bdc14b4cf3ed8be779cf47d6edad8765f47111ec594a55949574d6d2d752ec83` and `driftVerdictV1` with its type from `b207a83237c5a03d33b083f18282377af979eeac31da7f8e3b0b3e79663d26e0`. Existing replica callers use the exact directory and four-argument verdict contracts. Other checkpoint and trust-tracker behavior was preserved.

Trust suite passed 7 tests and 99 assertions including the Python oracle in `20261213T000711613Z-74741-7v04qf`; the state suite in that run could not load due to missing peer-owned `outranksV1` in clash. Direct tests of both exports, all four drift cases and a real directory fsync passed in `20261213T000725121Z-74888-v4k1aq`.

## Tracker resolution and bounded waits

Restored the tracker and classifier exactly from published blob `b207a83237c5a03d33b083f18282377af979eeac31da7f8e3b0b3e79663d26e0`: a resolved key clears its wait, publish lag and store-ahead lose trust only after 300 seconds, and ignored refusals remain neutral. Updated the schema and language-neutral fixture; the independent Python oracle exercises the reset and exact boundary.

Managed Bun run `20261213T001320978Z-78579-gie2j1` passed all seven trust tests. Replica clash advanced past the missing tracker method, but its 20 fleet cases now fail at `replica.book.hasPrefix` missing in `replica/🟦️.ts:2835`; this is a separate unresolved owner contract. The three non-fleet clash tests passed.

## Book byte-prefix restoration

Restored `ReplicaBookV1.hasPrefix` verbatim from published predecessor `0dbe111116148f277f100d18592e4c3e27f7c4b0eb68d6fd559154a9ee89bb10`; its page, offset and length fields are unchanged in the current book. A language-neutral UTF-8/length fixture is compared against SQLite in the book test. Run `20261213T001623650Z-80769-pve9ge` reproduced the missing method, and `20261213T001645192Z-80948-xr06s3` passed all 70 byte-prefix comparisons. The replica clash suite was started in `20261213T001652109Z-80999-974upl` and advanced beyond the previous missing-method failure.

The clash run passed multiple fleet cases but reported a fleet code digest divergence in one case while live source was changing; the run had not finished at the time of this note.

## Canvas layer painters

Restored `drawGumballGhost` and `drawLocalDrag` verbatim from published g1-m05 segment 75 blob `0e9f57d0ec981f73b6af54128027d922435fbf9f6a6ad650296bf56139aeefbc`, preserving the rest of the live layer-paint file. Direct layers-session import in run `20261213T001933057Z-86684-au7dyl` advanced to missing `createFrameCoalescer` from pointer-lane. A published pointer-lane candidate is `60c4e714adbb03fe83bea69714cc9c8dfb139010fa13a18f44f91de94d752675` (g1-m05 segment 74). The gumball module also lacks the imported `Canvas2dGumballGhostShape`; its published candidate is `8feb895c7d1130ab01f9427937b8b0842d9488fbd833de32d15d65c0735dd2a2` (segment 75). Both separate owners remain unresolved.

Restored checked published pointer-lane `60c4e714adbb03fe83bea69714cc9c8dfb139010fa13a18f44f91de94d752675` and gumball `8feb895c7d1130ab01f9427937b8b0842d9488fbd833de32d15d65c0735dd2a2`, after comparing the full diffs; restored the corresponding three layer metadata fields. The direct live layers-session import passed in `20261213T002115276Z-87511-e98fok`. Focused coalescing, drag-path and existing-fixture ghost-shape checks passed in `20261213T002138718Z-87704-xt7z5c`.

Canvas files: `📐️Canvas2dHost/🖍️layer-paint/🟦️.ts` (published `0e9f57d0ec981f73b6af54128027d922435fbf9f6a6ad650296bf56139aeefbc`), `📐️Canvas2dHost/👆️pointer-lane/🟦️.ts` (`60c4e714adbb03fe83bea69714cc9c8dfb139010fa13a18f44f91de94d752675`), and `📐️Canvas2dHost/🧭️gumball/🟦️.tsx` (`8feb895c7d1130ab01f9427937b8b0842d9488fbd833de32d15d65c0735dd2a2`). The paths are below `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/`.

Renderer React `tsconfig.json` includes all target and element TypeScript and TSX files without excluding tests, and its explicit `typecheck` invokes that config. Its project default inputs include elements and engine tests; that alone does not establish that Play executes or imports those tests. The project declares no `build` target.

## Interpreter menu owner investigation

`PanelMenuOwnerContext` appears only in the tree-window menu test in current renderer source: there is no corresponding consumer or provider in the live interpreter. The g1-m14 published interpreter-context `5a1512dc40e03ec891863d8deb1c47967f94376bf8b453b8dabc9e42486dc47c` matches the live owner and has no such context. Adding a bare Provider would leave the expected row menu behavior unimplemented; no source change was made without an authored coherent owner and consumer. Further origin-history scans were still in progress at the time of this note.

## Intake slice and Canvas verification

Restored only the additive intake-slice hunk from `027cd557825337022163b36b9af9b9bddf48845773e3966e0de9bda3ce3aa4d5` after verifying live exact base `cd785e21d31f95f4ca8d10bbfc5c920e43cd9302a0aea2bb834b2ead268cbdfa`. Run `20261213T002542135Z-90199-q5r7gn` reproduced the missing export; `20261213T002554424Z-90398-tvbe85` passed both focused tests and 4104 assertions. No current production caller uses this restored helper.

Read-only git status `20261213T002604814Z-90574-k9tkyf` reports the three assigned Canvas files modified. Recheck `20261213T002613679Z-90656-14l6qx` confirms pointer and gumball bytes match published blobs; layer-paint differs only in the three omitted property comments and region-marker positions. Before editing, the live-to-published diffs were checked and consisted of the recovered features.

## 16 GiB graph admission investigation

Read-only inspection of run `20261213T010746358Z-17736-zkj96d` observed graph at 91,325 source observations, then a 4,825 MB upgrade wait. A capacity snapshot showed graph-plan PID 18003 holding 86 MB with 3,222 MB observed, parent Play retaining 2,536 MB with 417 MB observed, host floor 3,276 MB and 346 MB headroom. The graph upgrade waiter advertised 87 MB minimum but was denied for memory. The later snapshot had no waiter yet still held 86 MB; the log continued to repeat the same observation count with a silence/hold suffix, so no successful progress was established.

The gate contract `🌡️host-capacity/🎫️gate/🟦️.ts` says an in-place grow can admit a reduced upgrade, but both TypeScript `📏️decision/🟦️.ts` and Rust `📏️decision/🎫️queue/🦀️.rs` restrict their `shrunk` path to `replaced` absent. The alone-only override excludes a graph plan while unrelated retained Play and MCP grants exist. This is a concrete implementation discrepancy requiring a focused dual-language regression before any change; current evidence does not establish that it is the only cause of this particular stall. The existing native slice lane can reserve a separately funded worker, while the supported hold-and-wait policy requires every root grant to be stalled before preemption; neither proves a safe live action here. No process or capacity setting was changed.

## Reduced in-place graph growth

The gate converts increments into absolute requested and minimum reservations (`🎫️gate/🟦️.ts:810`); the shared `🪢️in-place-growth/🧫️fixtures/partial.json` and independent Python oracle exposed the missing partial upgrade: before the fix, run `20261213T011353113Z-21846-xxqyym` waited despite 2,000 MB safely available against a 1,500 MB minimum, while insufficient/full/critical controls passed.

TypeScript and Rust queue decisions now admit only nonquiet, non-rebuild in-place graph-plan upgrades at a partial booking capped by the observed-memory and budget limits, strictly above the existing reservation and at least the requested minimum, after existing priority/pressure barriers and subject to existing CPU admission. Run `20261213T011540618Z-22958-9i89ap` passed the four oracle vectors, two partial-start checks and lane-loan regression (7 tests, 42 assertions). An equivalent Rust test reads the same fixture; it has not been compiled or run because the active graph must not be contended. No promotion or active-process change was performed.

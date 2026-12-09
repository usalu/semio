# 3D selection and command latency: where the 2-3 s goes (2026-12-09)

Measured in a separate headless Chromium context on http://127.0.0.1:6087 (published wasm of 15:01, 3D editor, 1600x1000), one click per run, no Playwright polling inside the timed window (the matrix `until()` loops run `getByRole` aria queries inside the page every 40 ms; that alone adds main-thread load, so the probes use in-page `Worker.postMessage`/`message` hooks, a 16 ms in-page poll for the Inspection tree, a `longtask` observer and CDP profiles). Probes: `matrix-v3/lat-click.mjs`, `lat-click3.mjs`, `lat-idle.mjs`, `lat-idle2.mjs`, `lat-idle3.mjs`, `lat-vs.mjs`, `lat-seq.mjs`, `lat-bp.mjs`, `lat-tree.mjs`, `lat-wprof.mjs`, `lat-probe.mjs`, `lat/*.mjs|ts`.

## Verdict

1. The floor (about 1.7-2.3 s for every document-changing command, shared by select, delete, undo, checkout, transform toggles) is guest CPU in the wasm worker, not a timer, poll or round trip. About 1.55 s of a 1.8 s selection is wasm turns that each take 150-320 ms. Worker CPU profile of one click (3.5 s window): wasm 1469 ms, jco async-task glue 347 ms, host clock 40 ms, idle 2927 ms. Not fixed here (Rust, see "Open").
2. One host-side defect was found and fixed: an idle refresh loop on the Artifact panel (9 refresh cycles per second, 70 % busy main thread at rest, every command queued behind it).

## Breakdown of one click (Artifact closed, no loop; ms from pointerdown)

| t | event | guest ms |
|---|---|---|
| 0 / 88 | pointerdown / pointerup (host pick is synchronous, no wait) | |
| 291 | turn, command ingress continuation (`more-work`, no event) | 180 |
| 580 | next continuation | 288 |
| 590-620 | 3 small turns | 9, 26, 3 |
| 621-623 | `startJob` + one `stepJob` (reserved tool job: 1 crossing, `step_coarse` works) | 0 |
| 684 | `job-completed` turn | 61 |
| 749-755 | patch-ack model, results | 1 |
| 928 | continuation after the job | 172 |
| 1192 | continuation | 263 |
| 1202-1244 | 3 small turns | 9-18 |
| 1266-1404 | surface-visible refresh of model, results, artifact, inspection, results panel, history | 21, 17, 14, 17, 15, 73 |
| 1762 | patch-ack inspection (worker-owned drive, 28 polls) | 321 |
| 1773-1785 | reply (`message`) turns | 11, 2, 5 |
| 1998 | Inspection tree shows the selection | |

Highlight (presence patch, `patches=2`) is at about 690 ms, Inspection at 1.7-2.3 s. Queue time between main thread and worker is 0-1 ms on every turn (no wakeup latency); there is no fixed timer, debounce or poll in the path (the `setTimeout 25` command-page backpressure loop is the wgpu bridge, not the browser worker). Crossings per click: about 60 turns, 1 startJob, 1 stepJob, 1 job-completed; the 130-crossing job drive is gone.

Heavy turns copy a lot: the two first continuations report `copiedBytes` 2.65 MB / 11.7k items and 1.2 MB / 15.1k items (retained clone receipt), the small turns 2-100 KB. A selection copying a 2.6 MB retained structure per command is the prime suspect together with the build profile.

## Cause 1 (fixed): idle refresh loop on the Artifact panel

Evidence (idle, no mouse, 4 s): 36 `surface-visible` + 36 `patch-ack` turns (`lat-idle.mjs`), CDP main-thread profile of 2 s idle: 70 % busy in React render and tree-window measuring. The `viewState` of consecutive `surface-visible` events alternates between two values that differ only in `treeWindows[*].rows` of two nested containers (`load-cases/loadCase4:live` and `combinations/combination3:uls`, both below the viewport): `(live 1, uls 2)` then `(live 2, uls 1)` (`lat-vs.mjs`, decoded with `decodePackValue`). Cause: `treeWindowKeepOffscreenRowsV1` asks an off-screen container for the rows it currently holds; the guest answers the body budget with the other split of the same 3 rows, the observer re-asks what it was just given, forever. `reportWindows` only suppresses identical reports, so each swap schedules a partial refresh (guest turn, patch, ack, React commit, re-measure).

Fix (framework, TS, live in vite): `treeWindowPinOffscreenAsksV1` in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🪟️tree-windows/🟦️.ts`, applied inside `treeWindowServedRequestsV1`: an off-screen container keeps its previous ask while its `total` and `offset` are unchanged and the pinned body still fits `TREE_WINDOW_BODY_NODE_BUDGET` (matches the documented intent "a scrolled-away branch keeps whatever it last materialised instead of churning"). Visible containers and containers whose total changed are unaffected.

Guard (deterministic, counts asks, no wall clock): `🧪️tests/🪟️tree-windows/🧷️pinned-offscreen-asks/🟦️.tsx`, registered in `🧪️tests/🪟️tree-windows/🟦️.tsx`. A guest model swaps the split of two off-screen containers each round; the ask must be stationary after 2 rounds (fails on the old code: 2 distinct asks, passes now), and a container scrolled into view is still served. Run: `vitest run --config matrix-v3/lat/pin.config.mjs -t "keeps its last ask"` (2 passed; the existing 240 in-source tests of that file were skipped by the filter).

## Before / after

| | before | after |
|---|---|---|
| idle turns in 4 s, no input | 72 (36 + 36) | 0 |
| idle main thread | about 70 % busy | idle |
| click to Inspection (Artifact open, in-page poll) | 2224, 2304 ms | 2295, 1856 ms (noisy: a matrix run shares the machine) |
| click to Inspection (Artifact closed, no loop) | 1998, 1688 ms | same (floor is guest CPU) |

The loop fix does not reach the 100/300 ms targets by itself: it removes the idle burn and the queueing behind loop turns (panel opens that share the same worker and main thread), the remaining 1.7-2.0 s is guest wasm.

## Open: the shared floor (needs Rust/wasm work, not done here)

- The wasm is built by `native-fem-profile.toml` (`../☀️25/GET-FEM-3D-WORKING-END-TO-END-ON-EVERY-FEATURE`): `opt-level = 1`, `debug-assertions = true`, `overflow-checks = true`, no LTO, for all crates except the few listed at 2 or 3. The 245 MB core wasm has `strip = symbols`, so function names are gone (hot wasm functions `[327335]` 158 ms and `[327338]` 60 ms cannot be named). A release-like profile (opt-level 2-3, assertions off) for the fem component and the reactor/retained-clone crates is the cheapest candidate for a large factor; it costs a full rebuild (about 45 min or more) and was not started because the matrix and another pipeline user share the machine.
- Per command the guest runs about 4 continuation turns of 150-290 ms and one 320 ms patch-ack drive; the receipts show 1.2-2.6 MB `copiedBytes` per turn. Next step: a native test that drives one selection command and asserts the retained-clone `copied_bytes` per turn (deterministic), then remove the whole-document clone from the selection path.
- jco async-task glue is about 17 % of worker CPU (`createSubtask`, `AsyncTask`, `_withGlobalCurrentTaskMeta`) because the guest calls `host.operationClockUs` about 100 times per poll (173k calls in the traced session); batching or caching the operation clock per step would trim it.

## Files

Changed: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🪟️tree-windows/🟦️.ts`, `.../🗣️Interpreter/🧪️tests/🪟️tree-windows/🟦️.tsx`, new `.../🧪️tests/🪟️tree-windows/🧷️pinned-offscreen-asks/🟦️.tsx`. Ticket: this file and the `matrix-v3/lat*.mjs`, `matrix-v3/lat/` probes (inputs, kept); their outputs under `🗑️generated/lat*` were deleted.

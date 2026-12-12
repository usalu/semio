# FEM pick latency: where one selection click goes now, and what was fixed (2026-12-11)

Probes (inputs, kept): `matrix-v3/lat-pick5.mjs` (4 picks A,B,A,B per run, per-turn post/result log, `semio.hop.*` measures, long frames, CPU profile per pick, `ROW-SELECTED` = first tree row selection change, `INSPECTION-SHOWS-SELECTION` = the matrix's definition), `rr-origin.mjs` (React commit origins and why rows re-render), `enq-who.mjs` (which commands are enqueued), `trr-probe.mjs` (row reuse hit rate), `gt-pick.mjs` (guest call trace), `lat-wprof2.mjs` (worker CPU profile), `insp-timeline.mjs`. Outputs in `🗑️generated/lat5/` (delete with the ticket). Headless Chromium 1600x1000, dev servers, machine shared with peers. Numbers are pointer-down to shown, warm picks (the first pick of a session is 1.1-1.4 s: cold JIT, ignore).

## Breakdown before (wasm 05:44, TS as of this morning)

| part | 3D warm pick (shown ~600-790 ms) | 2D warm pick (shown ~1000-1100 ms) |
| --- | --- | --- |
| commands enqueued | 2 x `interactionSelect` at 19/39 ms | `canvasPointerDown` at 14 ms; `canvasPointerUp` only at ~453 ms (the gesture lane sends one command at a time and waits for the previous command's whole settle) |
| guest turns until shown | 10-13 (guest sum 80-100 ms, 9-11k copied items) | 26 (guest sum 830-930 ms, 61k copied items, 2 cascades of 11.7k + 15.3k + 2.1k + ... items) |
| postMessage hop | under 1 ms per turn (`queue=0`) | same |
| idle gap between turns | 65-180 ms summed | 90-130 ms summed |
| main thread (long frames in window) | 700-890 ms: 4-5 `Worker.onmessage` handlers of 80-160 ms each, all sync React flush of both trees (57 rows each, every row re-rendered), `World3dHost`/`WorldInstanceNode2 x47`, shared-border commit | 75-450 ms, mostly one tree flush |
| worker wait (result held by a busy main thread) | 430-780 ms of the window | 100-150 ms |
| DOM commit of the inspection patch | patch painted 693, commit 704 (partial, 90 ms) | inspection patch installed 556, painted 587, but DOM commit only at 1001: `runUiRefreshPass` published window and panel bodies after `refresh.sections` (4 framework section turns, 410 ms, queued behind the pointer-up cascade) |

## Top costs and fixes

1. Tree re-render storm (3D main thread, also 2D): every guest-driven change (selection/hover presence, any revision) rebuilt all rows into fresh objects, and `Tree` handed fresh context values and handlers to every row, so 57 rows x 2 trees re-rendered 5 times per pick (dev React 335 ms). Root fix (TS, live): `Interpreter/♻️tree-row-reuse/🟦️.ts` (walk-to-walk reuse of row and section data by a signature of record identities plus the host marks a row reads; persistent pick/key tables), `node-tree/🟦️.tsx` (`TreeView` uses it, memoized `Tree`, drag controller no longer re-created per walk), `Tree/🌿️state` (memoized open-state context), `Tree/🟦️.tsx` (memoized root context, handlers behind a stable context with latest-ref proxies), `Tree/📏️row-alignment` `TreeNestedProvider` (memoized nested level context, used by item, section, sortable item), `Tree/🪢️views` (rows read their section through a ref, comparator ignores fresh `path` arrays). Result: React commits per pick 85+89+49+56+56 ms to 39+39+22+5 ms; only the rows that really changed re-render.
2. Pane bodies gated behind chrome sections (2D shown time): `ShellHost/🔁️contributions-refresh/🟦️.ts` now publishes window and panel bodies right after the body response and before the section request (sections still publish after). The inspection DOM no longer waits for 4 section guest turns that queue behind the pointer-up command. 2D 1000-1100 ms to 575-590 ms.
3. Guest cost of one pointer command (2D, remaining): see brief below. 3D has no guest bottleneck (100 ms).

## Before / after (shown = INSPECTION-SHOWS-SELECTION, ms after pointer down; row = first tree row selected)

| scenario | before | after |
| --- | --- | --- |
| 3D pick B / A / B | 793 / 606 / 744 (and 777 / 599 / 741) | 665 / 452 / 500 (second run 564 / 437 / 527) |
| 3D first row effect | 413 | 306-412 |
| 2D pick B / A / B | 1000 / 1036 / 1105 (and 1041 / 1073 / 1051) | 575 / 591 / 589 |
| 2D first row effect | 587 | 538-591 |
| React commits per 3D pick (dev) | 5 big, 335 ms | 3 mid, 105 ms |

Budget 300 ms is NOT met: 3D is now bound by dev-React plus the r3f scene instance re-render (WorldInstanceNode2 x47, 4 commits, ~45 ms) plus ~100 ms guest plus main-thread install; 2D by the guest. The latency rows should run against `serve-prod-react.sh` (production React about 2.2x cheaper in render; not running now, ports 6090/6091 were down).

## Tests

- `Interpreter/♻️tree-row-reuse/reuse.test.ts`: 3 pass (same object on same signature, only changed row rebuilt, unseen rows and tables pruned, scope change retires all).
- `Tree/🧪️tests/row-reuse.test.tsx`: 1 pass (changing one row re-renders only that row; fails on the old Tree where every row re-rendered).
- Existing: `bunx vitest run --environment jsdom "🧱️elements/🌳️Tree" "🧱️elements/🗂️WindowChrome"` 75 pass; Interpreter in-source suite (`matrix-v3/interp-vitest.config.mjs`) 241 pass, 1 fail in `surface-scene-lanes` ("every declared lane must settle", the peer's in-flight 3D scene lane work, not touched here). `tsc` OOMs at 4 GB (not run).
- No unit law for the refresh ordering (the pass lives in a hook); evidence is the browser trace: inspection commit now follows its patch paint instead of `refresh.sections` (2D).

## NEEDS RUST brief (2D pointer commands, 430 ms each, two per click)

Evidence: `enq-who.mjs 2d`: `canvasPointerDown` then `canvasPointerUp`, both full pipelines. Per command the guest runs ~6 turns: first turn 11.7k items / 2.68 MB copied (129 ms), second 15.3k / 1.16 MB (113 ms), then 2.1k, 150, 280 (159 ms): about 29k items and 4.1 MB, ~430 ms. 3D `interactionSelect` is 6.6k items, 56 ms. Worker profile (2D, `lat-wprof2.mjs`): 76 percent wasm, 15 percent jco glue (clock reads are already strided, 32 ms; not the issue). Guest trace: 12.5k `operationClockUs`, 164 polls per pick.
1. `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/.../✏️editor/🕹️interaction/🖱️canvas-gesture/🦀️.rs` `pointer_up`: for the default pick utility the press already emitted `interactionSelect` and no gesture is tracking, so the release only returns `partial_window_refresh(body)` yet pays the whole 430 ms pipeline. Return `Emit::default()` (no refresh) when `!gesture.tracking && !cancelled`. Expected: -430 ms of guest work per click (2D guest 900 to 450 ms), and the host then needs no second cascade.
2. The same pipeline first turn copies 11.7k items for a command whose view did not change although the view cache law says 938 items: the browser misses the `SurfaceContexts::view_cache` (`⚛️reactor/🪟️surfaces`, `custody/🛂️manifest`). Add a hub-fem law that sends the exact browser `canvasPointerDown` and `canvasPointerUp` commands (kind 1 pages, 1.67 KB) and asserts <= 1 100 items; likely the key hashes bytes that differ per pointer position or window binding.
3. Continuation turns 2-5 of a command (15.3k items, 113 ms): the retained re-publication after a no-op selection effect; skip republishing unchanged surfaces (compare before commit).
Expected total for 2D: shown from ~580 ms to ~250-300 ms.

NEEDS RUST: 2D `canvas-gesture::pointer_up` no-op release still runs a full 430 ms refresh pipeline and the view cache misses in the browser (brief above); TS fixes (tree row reuse, bodies before sections) are live, 3D median 450-500 ms dev, 2D 580 ms.

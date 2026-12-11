# FEM selection pick: React render cost (2026-12-10)

## Attribution (3d editor, headless, dev React, `matrix-v3/sel-rr.mjs`: React DevTools hook, per commit component counts, hook diffs)

Before, one pick produced three React commits: inspection tree 53 ms (60 `TreeItem` mounts, legitimate: the selection replaces the Schema rows by the entity rows), a whole-shell commit of 55 ms (`FrameworkOsShellInner` state; WindowChrome x13, ChromeControlHint x30, Icon x33, Panel x10, PanelTabButton x10, SelectView, UISearch, InputView), then 22 ms (tree rows, World3dHost).

Cause of the whole-shell commit: hook diff of the shell reducer state shows `windowUi.windowUiByWindowId{fem3d-model{component,children}, fem3d-results{children}}`. The refresh after a pick re-fetches the window bodies (the scene packet republished on every selection) and stored the `BuiltNode` of each window in the shell state, so every body change was a shell state change. Panel bodies and spawned windows already live in stores outside the state (`panelBodyStoreByKey`, `publishBuiltNodesV1`); primary windows were the leftover.

## Fixes

1. Window bodies leave the shell state (root cause). `WindowUiState.windowUiByWindowId` now holds `WindowUiHeadV1 = {store, activity}` per window instance. `contributions-refresh` publishes bodies with `publishWindowBodiesV1` (store reload outside render, structurally equal body keeps its node) and dispatches `windowUiHeadsV1`, which keeps head and record identity while store and activity are unchanged. `mode-windows` feeds `InterpretedUiNode` the head's store. A body change now re-renders only the mounted window tree; the shell reducer sees a change only when a window gains its store or its activity flips.
2. `shared-border.ts` commit: reads before writes. New frame hosts used to read `getComputedStyle(...).position`, then write `position` and `append(svg)`, and the sizing loop wrote the overlay style and then read computed border widths and `parent.offsetWidth`, so every frame forced a style/layout recalculation (hot lines in the CPU profile: the border-width read 27 ms, the position read 12 ms, `offsetWidth` 5.6 ms). Now: host placement writes are deferred (`placements`), border widths are read for all frames in one pass, then all writes run; `sizeSharedBorderOverlay` takes the already measured `offsetWidth/offsetHeight` (new optional parameter) instead of re-reading them.
3. Tree rows: `useTreeValueControlsFit` wrote the caption attribute, then read button widths, per row mount (23 ms `readTreeValueControls` self time for one pick, one forced layout per row). Fits are now queued per microtask (before paint) and run in three phases (write all, read all, write all); columns without buttons/inputs are neither written nor measured.

## Measurements (same machine, other agents running, so only ratios are meaningful; dev React, `lat-click4.mjs`, CPU profile of one pick)

| | before | after |
| --- | --- | --- |
| shell commit (`FrameworkOsShellInner`) | 55 ms | gone (no shell state change on a pick) |
| React `performWorkOnRoot` total | 241 ms | 223 ms (tree mount 57 ms, window bodies 31 ms, rest small) |
| `shared-border` commit total (all commits of the pick) | 90-95 ms | 41 ms |
| pointer-up to inspection shows selection | 1292 ms | 1078 ms |

Remaining React work after the fix is the 60-row tree mount (57 ms dev) and the window body reloads (World3dHost x2, 31 ms, the peer scene-overlay topic). `readTreeValueControls` self 23 ms is now one batched read.

## Dev vs production React

The shipped app is production; framework code reads neither `NODE_ENV` nor `import.meta.env.DEV` (grep over `🔨️modules` and `🛍️products`: no hit), so no correctness check hangs on the dev flag. Running the vite dev server with `NODE_ENV=production` (mode stays `prototype`, on-demand TS, no minify, `SEMIO_VITE_HMR=0` already disables refresh) optimizes react/react-dom/r3f from their production builds and compiles JSX without `jsxDEV`. Added `matrix-v3/serve-prod-react.sh start|stop|check [2d|3d]` (2D on 6090, 3D on 6091, own vite cache dir `native-fem3d-prodreact`, never touches 6086/6087; `lat-click4.mjs` takes `LAT_URL`, `run.mjs` takes `--url`). I did not change the shared vite config: an env launched server needs no config change, and the matrix servers belong to the coordinator.

Measured factor (same pick, CPU profile): React `performWorkOnRoot` 223 ms dev, 103 ms production (2.2x); `exports.jsx` (dev `createTask` capture) 65 ms dev, absent in production; shared-border commit 8 ms in the production page profile. Recommendation: the matrix keeps dev React for the correctness rows and runs the latency rows (budget 300 ms) against `serve-prod-react.sh` (`run.mjs ... --url http://127.0.0.1:6091/`). The matrix `--only sel` rows were run on both servers while the machine was heavily loaded by peers (effect 1.0-1.8 s dev, 2.6 s production, whose vite had to transform every module cold on first load), so those rows are not comparable and still SLOW; the page-profile numbers above are the evidence. A rerun on a quiet machine with a warm prod server is needed to put the production factor on the matrix rows.

## Laws

- `🏛️ShellHost/🧱️built-node-stores/window-bodies.test.tsx` (vitest jsdom, config `matrix-v3/wb-vitest.config.mjs`): 2 pass. Render counts on a body change: shell 0 extra renders (record identity kept), body view re-rendered by its store only; a repeat publication renders nothing; the record moves only when a window gains a store or its activity changes. Fails on the old state shape by construction (the node itself was the state).
- `🗂️WindowChrome/shared-border.test.tsx` new law "reads every measure before its first write..." plus the 57 existing tests: 58 pass (`bunx vitest run --environment jsdom "🧱️elements/🗂️WindowChrome"`, in `🔨️modules/🖱️ui`).
- `🌳️Tree/🗜️value-controls/🪝️fit/fit.test.tsx`: 1 pass (10 rows with buttons: all caption writes before the first width read, controlless columns untouched).
- `bunx tsc --noEmit -p tsconfig.json` in `🛍️products/💻️os`: 0 errors.
- Browser: `sel-rr.mjs` after the fix: no `FrameworkOsShellInner` commit on a pick; `sb-reads.mjs` counts reads per shared-border commit (no read slower than 1 ms).

## Changed files

`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/`: `🐚️Shell/🗃️state-shapes/🟦️.ts`, `🏛️ShellHost/🧱️built-node-stores/🟦️.ts` (+ `window-bodies.test.tsx` new), `🏛️ShellHost/🔁️contributions-refresh/🟦️.ts`, `🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🟦️.tsx`.
`🧰️framework/🔨️modules/🖱️ui/🧱️elements/`: `🗂️WindowChrome/shared-border.ts` (+ test), `🌳️Tree/🗜️value-controls/🪝️fit/🟦️.ts` (+ `fit.test.tsx` new).
Ticket inputs: `matrix-v3/sel-rr.mjs`, `sb-reads.mjs`, `sb-prof.mjs`, `serve-prod-react.sh`, `wb-vitest.config.mjs`, small edit of `prof-incl.mjs` and `lat-click4.mjs`. Generated logs and profiles in `🗑️generated/rr`, `🗑️generated/lat` are to be deleted with the ticket. Note: `shared-border.ts` also carries a peer's uncommitted `isPaintOnlyStyleChange` edit, untouched.

READY (TS live)

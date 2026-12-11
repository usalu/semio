# FEM 2D gumball first-effect parity with 3D (2026-12-10)

## Root cause
- 3D: the gizmo is drawn by the world canvas from the local `GumballPose`, so the first canvas draw after a pointer move happens in the same frame (16-39 ms); the stream ticks to the app only update the model later.
- 2D: the gizmo is a DOM SVG overlay (`Canvas2dGumballOverlay`). A LIVE gesture (FEM 2D sets `liveDispatch`) drew NO local feedback at all (the ghost existed only for non-live gestures, in SVG). The first canvas paint was therefore the app's stream-tick result (about 164 host turns per tick), 476-1084 ms. The matrix measures input to the first large-canvas draw (`cam-probe.mjs`), so an SVG feedback would not count either.

## Fix (TS only, live)
- `Canvas2dHost/🧭️gumball/🟦️.tsx`: pure `canvas2dGumballGhost(gesture, view, x, y)` returns screen-space shapes (move: axis offset segment and ring, turn: arm to pointer, scale: reach ring, pivot dot). The overlay calls the new `onGhost` prop on press and every move BEFORE dispatching, for live and non-live gestures, and with `null` on release/cancel. The SVG ghost and `LocalPreview` state are removed (one implementation).
- `Canvas2dHost/🖍️layer-paint/🟦️.ts`: `drawGumballGhost`.
- `Canvas2dHost/🗂️layers-session/🟦️.ts`: `JsonLayersCanvasSession.setGestureGhost` stores the shapes and repaints synchronously; `renderFrame` paints them last, so later scene updates keep them until release.
- `Canvas2dHost/🟦️.tsx`: stable `onGhost` wired to the session.
- Commit/undo path unchanged: the stream and commit dispatches are the same payloads.

## Laws
- New `Canvas2dHost/🧪️tests/👻️gumball-ghost/🟦️.tsx` (4 passed): ghost handed in the same event before each dispatch and cleared on release; move ghost offset re-derived with `gl-matrix`; scale ring and turn arm; session painter draws every shape kind.
- `🧱️gumball-body-overlay` (2 passed, was in NO runner include, now included) and `🧪️gumball-dispatch` (37 passed) stay green.
- Both new suites registered in `🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts`.
- Run: `NODE_OPTIONS=--experimental-transform-types bash gb2d-vitest.sh <path>` (ticket folder; bundle loader as native config load currently fails on a peer's parameter-property file).

## Browser matrix (2d, `--only`, out `🗑️generated/gb2d/{3,4}`)
| row | before ms | after ms |
|---|---|---|
| gumball.translate | 601 | 4 |
| gumball.rotate-small | 515 | 48 |
| gumball.rotate-large | 476 | 38 |
| gumball.scale-axis | 578 | 8 |
| gumball.scale-uniform | 703 | 36 |
| gumball.pointer-cancel | pass | pass |
Commit still lands in the document: commands 5->23 (history gains the gesture), geometry laws (centroid, distance ratios, axis factors) pass, and `gumball.undo-step` reverts the image and changes the history (commands 26 -> 29, undo works).

## Not solved here
- `2d.gumball.undo-step` is still SLOW (1511 ms, was 1084): Ctrl+Z latency is the host turn cost of a document edit, not a gesture preview; belongs to the host-turn-overhead peer.
- The document geometry itself still moves only with the app's stream ticks (as in 3D); a local geometry preview would need a Rust meta field (not done).

## Regression after the overlay lane wasm (2026-12-10, appended)
Symptom: `2d.gumball.translate` FAIL "no gumball handle found for Move". Screenshot showed neither the gumball nor the selection ring in the Model window although the tree had the node selected.

Cause (TS, not my ghost path): `PagedSurfaceView` in `🗣️Interpreter/🖼️surface-views/🟦️.tsx` assembled every surface with the plain `sceneFromLanes`, which puts the arrived overlay carrier into `scene.overlayLayersJson`. `Canvas2dHost` reads only `scene.layersJson`, so the hover/selection rings, the gumball meta layer (thus the gumball SVG and the `Transform` option effect) and the marquee never reached the host. `canvas2dSceneFromLanes` (which folds the overlay onto the structure layers) was exported and tested but called by nobody.

Fix (live): `🔌️surface-bridge/🟦️.tsx` gets `surfaceKindSceneFromLanes(kind, spine, texts)` (canvas-2d goes through `canvas2dSceneFromLanes`, every other kind through `sceneFromLanes`); `PagedSurfaceView` uses it (memo deps include `component.kind`). No Rust change, no wasm rebuild needed.

Browser (`--only`, out `🗑️generated/gb2d/6`): gumball.translate 43 ms, rotate-small 24, rotate-large 40, scale-axis 18, scale-uniform 49, pointer-cancel PASS (all functional laws pass). `gumball.undo-step` still SLOW (1584 ms, host turn cost). All 8 `2d.sel.*` rows are functionally correct (selection sets right, marquee 20 entities) but SLOW 1.2-2.5 s, the same tree-selection/publication latency as before (down-to-shown about equals effect), not related to the overlay fold.
Not added: a vitest for the bridge routing (the bridge imports the whole React interpreter; the fold itself is pinned by the existing `canvas2d-scene-lanes` laws).

READY (TS live)

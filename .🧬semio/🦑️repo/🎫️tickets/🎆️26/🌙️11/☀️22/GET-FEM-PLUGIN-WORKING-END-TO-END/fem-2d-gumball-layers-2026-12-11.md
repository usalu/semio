# FEM 2D gumball layers: stale-overwrite regressions (2026-12-11)

## Rust (2D `editor_app`)
- Cause: replica stale overwrite reverted the test helpers, not production and not the layers JSON format. `canvas_scene` in `◻️2d/.../🧱️model/🧪️tests/🔬️unit/🦀️.rs` and `results_scene` in `📊️results/🧪️tests/🔬️unit/🦀️.rs` were back to `scene.merge_lane(...)`, which cannot read the overlay carrier's `<len>\n<payload>` wire text, so the overlay JSON failed to parse. Production (`structure-and-live-layers`, `📊️results`, `canvas-gesture`) still carries `overlay_layers_json`; the gumball test still reads `folded_layers_json()`.
- Fix: both helpers use `scene.merge_carrier(...)` again (the intended 12-10 state).
- Law: `cargo test -p semio-s-artifact-fem-2d-editor --test editor_app` (lane C:\t\gb, deleted): 155 passed, 0 failed (includes the gumball test, and `live_visual_replay` and the rest).

## Browser (TS): 2D gumball not drawn
- Cause: `🧰️framework/🛍️products/💻️os/.../🗣️Interpreter/🖼️surface-views/🟦️.tsx` (the paged surface view) was restored from a stale copy that called plain `sceneFromLanes(spine, resolved, lanes)`, so the canvas-2d overlay lane was collected (`surfaceLaneTexts`) but never folded into `layersJson`. The newer copy (`.cache/f/lost/1796996267665-000000-g1-server/...surface-views/🟦️.tsx`) calls `surfaceKindSceneFromLanes(component.kind, ...)`.
- The other TS pieces are intact: `🛤️lanes` (`canvas2dSceneFromLanes`, `canvas2dFoldedLayersJson`, overlay lane entry), `🚚️lane-contract` (`sceneOverlayLaneText`), `🚚️surface-scene-lanes` (`overlayLaneText`, overlay branch), surface-bridge (`surfaceKindSceneFromLanes`; it had no caller left).
- Fix: surface-views imports and calls `surfaceKindSceneFromLanes(component.kind, spine, resolved)` and lists `component.kind` in the hook deps. Only those 4 lines changed; the peer's `carrierSerial` naming was kept.
- Browser verification: see the last section.
- Second stale piece: `🧰️framework/.../🎬️scene/🛤️lanes/🟦️.ts` line 4 re-exported `sceneOverlayLaneWire`, which exists nowhere (`🚚️lane-contract/🟦️.ts` does not export it, no caller anywhere, no backup defines it); every FEM boot failed with "does not provide an export named". Not my edit (the file was last written by the 15:53 restore); I removed the dangling name from the re-export, so the file is consistent with its sources.

## Verification
- `matrix-v3/run.mjs 2d --only util`: 10 PASS, 1 SLOW (`direct-click` effect 512/300 ms under load, not gumball). `transform-gumball` redPixels=360; option-move/rotate/scale-axes/uniform-scale gumball pixels 1535 -> 799/1400/1247/1252 and back to 1535.
- `boot2d-probe.mjs`: "Converged · 23 / 512 · Residual 5.639e-9". `rs-boot3d-probe.mjs` (3D): boots to "Case: dead", no pageerror.
- Lane C:\t\gb deleted; run outputs under `🗑️generated/gb` (delete at ticket close).

## Changed files
- `◻️2d/.../🧱️model/🧪️tests/🔬️unit/🦀️.rs`, `◻️2d/.../📊️results/🧪️tests/🔬️unit/🦀️.rs` (`merge_carrier`)
- `🧰️framework/🛍️products/💻️os/.../🗣️Interpreter/🖼️surface-views/🟦️.tsx` (`surfaceKindSceneFromLanes`)
- `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🟦️.ts` (dropped dangling export)

Re-check these 4 files after any further replica restore; the wasm does not need a rebuild for the TS fixes.

READY FOR WASM

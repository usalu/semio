# OVL Result (12/11)

## Finding
HEAD (commit 771) holds only the TS test; no copy of the overlay lane exists in git, `.cache/f/lost` or stale-author dirs. The lane was re-implemented from `fem-selection-overlay-2026-12-10.md`. Only the 12 plugin producers still had `overlay_layers_json`.

## Done
- semio-ui-scene-doc: `scene_overlay_wire/unwire` (`<utf8 len>\n<payload>`, canonical header), `SceneDoc::{overlay_lane, carrier_text, merge_carrier}` (defaults: none); re-exported via semio-ui-scene.
- world3d: `WORLD3D_SCENE_LANE_OVERLAY`, `World3dSceneLane::overlay()` (Selection only), no manifest ref for overlay lanes, `overlay_lane` impl.
- canvas2d: `overlay_layers_json`, `OverlayLayers` lane (4 lanes), `CANVAS2D_SCENE_LANE_OVERLAY`, `folded_layers_json()` (Cow, text splice), pack/value codecs, typed catalog.json field.
- Consumers: reconcile `merge_scene_lanes` (overlay via merge_carrier, works with empty manifest), handoff match arm, plugin window `scene_surface`/`prepare_scene_pages`/`scene_surface_from_pages` (wire-wrapped, always inline, never resource-paged) and borrowed canvas2d pager, wgpu readers (gumball meta, shape fills, gestures, validator, reserve items) read `folded_layers_json()`; artifact-app-instance-laws use merge_carrier.
- TS: `SceneLane.overlay`, `sceneOverlayLaneText/Wire`, `canvas2dFoldedLayersJson`, `canvas2dSceneFromLanes` folds, WORLD3D selection + canvas `overlayLayers` flagged, `Canvas2dScene.overlayLayersJson`, package exports, Interpreter `surfaceLaneTexts` overlay branch (keeps last complete text when torn, works with no declared lanes), `surfaceCarrierEpoch` keyed on per-record serial, test helper wraps overlay carriers, canvas2d lane test added to the scene test script.
- Fixtures: canvas2d `overlayLayers` lane + `foldedLayers`; world3d selection `overlay`, spine drops selection ref, `overlayWire` cases/refusals.
- Rust laws written: doc-unit (wire, trait), world3d-unit (selection moves no spine byte, torn refusal, wire cases), plane-unit (fold + overlay lane).
- 27 `Canvas2dScene {}` literals got `overlay_layers_json: None`; 14 more also lacked `raster_sources_json` (RC2 side-effect, plugins generation2d/animate/bim/fem/math + 2 framework tests) and got `raster_sources_json: None`. Scanner skips struct-update and fn-return sites.

## Verified-by
- `repo test-file`: canvas2d-scene-lanes (3), world3d-scene-lanes (3), Interpreter overlay.test.ts (2): all pass.
- `repo cargo check -p semio-ui-scene-doc -p semio-ui-scene-world3d -p semio-ui-scene-plane -p semio-ui-scene --lib` exit 0.
- Standalone rustc scratch (ticket generated/ovl/scratch.rs): fold and wire/unwire fns reproduce every fixture case.

## Not done / blockers
- `semio-plugin` check blocked by a peer fault: `semio-ui-contract-builder` "InputProps has no field `presentation`" (and `semio-ui-wgpu-paint` `idle_presentation` missing). So reconcile/renderer/plugin window edits and the FEM plugin crates are NOT compiled; wasm32 check of plane not run.
- Rust unit tests not runnable (scene crates need dev-deps outside the workspace; pre-existing). Tests are written, not run.
- Interpreter vitest suite, plugin literal edits unverified by compiler.
- Other files lost with commit 771: not compared (HEAD tree only differs by the stale test); no further loss found in overlay scope.
- No install needed (no repo/daemon code changed).

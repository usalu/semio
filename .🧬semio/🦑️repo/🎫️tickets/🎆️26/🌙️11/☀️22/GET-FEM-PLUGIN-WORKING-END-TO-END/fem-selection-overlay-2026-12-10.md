# FEM selection as an overlay lane, 3D and 2D (2026-12-10)

## Finding

Every world surface is a spine (`SurfaceProps.doc`: camera, domain, lane manifest with byte count and FNV hash per lane) plus one retained text carrier per lane. A pick moved the `selection` lane hash in the manifest, so the surface component (the "scene packet") was republished next to the selection leaf: 2 `set-component` ops per surface and a spine re-prepare in the TS intake. The structure lanes (`meshes`, `instances`) were already untouched by a pick. 2D carried the hover and selection emphasis rings, the gumball and the marquee as ordinary layers of `layersJson`, so a pick republished the whole layers lane and the spine.

## Design (domain-neutral, schema first, no compat layer)

An OVERLAY lane is ephemeral local state drawn on top of the cached scene. It has no entry in the spine manifest and its carrier text is self-describing, `<utf8 byte length>\n<payload>`, accepted only when complete (`scene_overlay_wire/unwire` in `semio-ui-scene-doc`, `sceneOverlayLaneText` in TS, one shared `overlayWire` case list in the world3d fixture). A selection change moves no spine byte and publishes one carrier leaf.

- `SceneDoc::{overlay_lane, carrier_text, merge_carrier}` (default: no overlay lanes).
- 3D: `WORLD3D_SCENE_LANE_OVERLAY`, `World3dSceneLane::overlay()` (only `Selection`); fixture `world3d-scene-lanes/🔣️.json` declares `overlay` and drops the selection manifest entry.
- 2D: new lane `OverlayLayers` / field `overlay_layers_json: Option<String>` on `Canvas2dScene` (all 36 literal sites got `overlay_layers_json: None`), `CANVAS2D_SCENE_LANE_OVERLAY`, fixture `canvas2d-scene-lanes` (lane plus `foldedLayers` cases). `Canvas2dScene::folded_layers_json()` (Rust, used by the wgpu readers: gumball meta, gestures, shape fills) and `canvas2dFoldedLayersJson` (TS, folded inside `canvas2dSceneFromLanes`) join base and overlay layers into one array, base first.
- FEM 2D producer: `fem2d_finish_canvas_layers` (replaces `fem2d_finish_canvas_layers_json`) splits layers flagged `"overlay": true` (hover/selection rings, gumball meta, marquee) into `Fem2dCanvasLayers.overlay_layers_json`; model window `render_with_progress` and the results window publish both lanes.
- Producer: `scene_surface`, `prepare_scene_pages`, `scene_surface_from_pages` wrap overlay carriers and keep them inline (never resource-paged). Consumer Rust: `merge_scene_lanes` merges overlay carriers via `merge_carrier`, a torn carrier is refused. Consumer TS: `surfaceLaneTexts` reads overlay carriers without a manifest and keeps the last complete text when torn; `surfaceCarrierEpoch` keys on a per-record serial (a record is copied on every patch op) so a same-length swap re-renders although no spine byte moved.

## Laws

Green (run):
- TS bun: `world3d-scene-lanes` + `canvas2d-scene-lanes` 6 pass (overlay flag pinned to the fixtures, wire cases, fold cases, assembled scene carries folded layers); `🗣️Interpreter/🚚️surface-scene-lanes/overlay.test.ts` 2 pass (selection change re-reads only the overlay carrier, instances text identical; torn overlay keeps the last selection).
- Rust, `🧰️framework` workspace, `cargo test -p semio-ui-scene-world3d -p semio-ui-scene-plane`: 26 and 25 pass, including `a_selection_change_moves_no_spine_byte_and_publishes_only_the_overlay_lane`, `an_overlay_carrier_is_self_describing_and_refuses_a_partial_arrival`, `the_overlay_wire_matches_the_language_neutral_cases`, `world3d_scene_spine_changes_only_for_the_lanes_that_changed`, `the_overlay_layers_fold_onto_the_structure_layers_and_move_no_spine_byte`.
- `cargo check -p semio-hub-fem-component --lib` (hub workspace, host target, the crate the wasm compiles) green, incl. reconcile crate and the whole FEM 2D and 3D plugin stack, run after the Canvas2dScene and FEM 2D producer edits.

Written, NOT run (no green claim):
- `🧪️tests/🪟️surface-carriers/🦀️.rs` (bounded delta, spine unchanged on selection): no Cargo target wires this file (pre-existing), so nothing runs it.
- 3D unit law `a_selection_change_publishes_only_the_overlay_selection_lane` (model window `🧪️tests/🔬️unit`, part of `editor_app`) and the whole `editor_app` suites of the 3D and 2D editors: the build was started and stopped after about 630 of about 800 crates (machine under the wasm build and peer load, one crate per 40 seconds), lane deleted.
- The Interpreter vitest suite (`surfaceWithLanes` helper now wraps overlay carriers), the 2D `emphasis`/`scoped-identity` laws.

## Incident, fixed

My bulk edit that added `overlay_layers_json: None` to `Canvas2dScene {` literals also hit function bodies `-> Canvas2dScene { ... }` (11 files; the coordinator restored two test helpers). `sp-c2d-audit.py` (ticket folder) re-scanned every changed `.rs` file for a `overlay_layers_json: None` that is not inside a struct literal and removed the 9 further wrong ones (plugins grid, viewer previews, bim plan, pdf page view, test fixtures and harnesses); a rerun reports none. Those plugin crates (not part of the FEM hub component) were NOT compiled after the repair; run `cargo check --workspace --all-targets` in `✏️s` once.
Earlier incident: backslashes dropped by shell writes broke `'\n'` in the doc crate, the world3d unit test and the TS lane-contract; repaired with Edit and checked.

## Lockstep with the wasm

The TS reader accepts exactly the format the Rust side writes (carrier text `<len>\n<payload>`, no manifest entry for `selection` and `overlayLayers`, folded 2D layers). The served wasm (13:00 build) predates this: it writes the selection lane WITH a manifest entry and raw (unwrapped) text, which the new TS overlay branch refuses (no valid length header), so with the old wasm the 3D selection highlight does not update. Rebuild the wasm before using the new TS; there is deliberately no compatibility reader.

Tree consistent for the wasm build: production Rust compiles (hub component native check green), TS and fixtures agree.

NOT READY: production code and unit laws are green, but the `editor_app` suites, the surface-carriers law, the plugin-workspace compile of the repaired non-FEM plugins and the browser matrix are not run

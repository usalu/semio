# FEM overlay lane: compile verification (2026-12-10/11)

Lane `C:\t\vc` (deleted), `-j 3`, one cargo at a time, flags per brief. The machine bugchecked once (lane wiped and rebuilt) and the disk filled once (lane `debug/incremental` deleted, `CARGO_INCREMENTAL=0` afterwards).

## Findings and fixes

1. `✏️s` workspace `cargo check --all-targets --keep-going` (820 crates): the only overlay-caused errors were
   - reconcile `handoff_verified_canvas2d_lane_digest` / `handoff_verified_world3d_lane_digest` (`🧰️framework/.../🔀️reconcile/🖼️surface-scene-and-row-nodes/🦀️.rs`): non-exhaustive on `Canvas2dSceneLane::OverlayLayers`. Fixed: `OverlayLayers` and `World3d Selection` are refused (overlay carriers have no manifest entry and merge through `SceneDoc::merge_carrier`); the Selection swap arm is gone.
   - `wfc grid2d preview` `scene()`: mangled `Canvas2dScene::base(...), overlay_layers_json: None`. Fixed (base already sets the field).
   No other mangled pattern remains (`('` line ends, `scene, overlay_layers_json`, duplicated fields: none).
   Remaining error, NOT overlay: `semio-s-spatial-kernel-semio-session` test `session_construction` (`RetainedAllocationEffect` vs `RetainedCloneGrant`), the retirement peer's in-flight work.
2. Replica clobber: at 05:30 a peer's whole-file writes (carrying a not-yet-existing `raster_sources_json` field and lacking every overlay edit) replaced 11 plugin files: FEM 2D results, model, structure-and-live-layers, grid, viewers, bim, animate. Nothing in `🧰️framework` defines `raster_sources_json`, so the workspace did not compile. Fix: the three FEM 2D files restored byte-identical from the displaced copies in `.cache/f/lost/1796925738433-0000{13,14,15}-g1-m10` (they differed from the live files only in the raster and overlay lines), and in the other 8 files `raster_sources_json: None` became `overlay_layers_json: None`. If the raster work lands later it must add its field next to `overlay_layers_json` and not overwrite the overlay edits (`canvas2d-scene` and the three FEM 2D files are the exposure).
3. 2D `model_window::the_model_body_draws_the_gumball_its_window_config_describes`: the gumball meta layer moved into `overlay_layers_json`. Contract: a consumer reads the base and overlay lanes folded (`Canvas2dScene::folded_layers_json`, the Rust twin of TS `canvas2dFoldedLayersJson`), and test helpers must merge carriers with `SceneDoc::merge_carrier` (unwraps `<len>\n<payload>`), not `merge_lane`. Fixed in the test: model unit and results unit helpers use `merge_carrier`; the gumball test reads `folded_layers_json()`. Production unchanged. Passes.
4. Root `C:\semio\Cargo.toml` listed the deleted member `🔌️mcp/🛡️front` (broken since 05:24, which blocked every root-workspace build, including the surface-carriers law); the line was removed.

## Laws run (native)

- 2D `editor_app` (`semio-s-artifact-fem-2d-editor`): 150 of 151 passed in the full run, the 151st was the gumball test (now passes); filtered rerun `model_window results_window`: 15 passed, 1 failed.
  - Failing: `model_window::live_visual_replay_is_deterministic_and_bounded` (`size < 64 KiB`, measured 128783 as `format!("{layers:?}")` of `fem2d_live_visual_layers`). It passed in the full run earlier in the day and the function carries no overlay change (only the `emphasis_ring_layer` flag, not used by it), so it is a Debug-size change from a peer's in-flight `Value` work, NOT overlay. Needs its owner.
- 3D `editor_app` (`semio-s-artifact-fem-3d-editor`): 129 passed, 1 failed, including `a_selection_change_publishes_only_the_overlay_selection_lane`. Failing: `command_cost::a_refused_one_shot_reports_its_refusal_and_files_no_command_row` (refusal now a `PluginLifecycleFailure` with a `Fault`, not a refusal that keeps params): inline-command / typed-command peer, NOT overlay.
- `surface-carriers` law: the crate is a member of the ROOT workspace (`C:\semio\Cargo.toml`), excluded from `🧰️framework/Cargo.toml`, and already has `[[test]] surface-carrier-pages`; no new wiring needed. Run from its own directory: `cargo test --test surface-carrier-pages` gives 9 passed, 0 failed, including `a_selection_change_publishes_a_bounded_delta_of_the_overlay_carrier_alone` and `world3d_scene_surface_republishes_only_the_lanes_that_changed`.

## Changed files

- `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🔀️reconcile/🖼️surface-scene-and-row-nodes/🦀️.rs`
- `✏️s/.../🀄️wfc/.../🔲️grid2d/.../👁️preview/🦀️.rs`
- FEM 2D `📊️results/🦀️.rs`, `🧱️model/🦀️.rs`, `🧱️model/🖼️structure-and-live-layers/🦀️.rs` (restored overlay), tests `🧱️model/🧪️tests/🔬️unit/🦀️.rs` and `📊️results/🧪️tests/🔬️unit/🦀️.rs`
- 8 plugin files with `raster_sources_json: None` replaced by `overlay_layers_json: None` (math geometry, procedural preview x3, animate tile-editor x2, bim section, bim kit)
- `C:\semio\Cargo.toml` (stale member removed)

NOT READY: overlay code compiles and all overlay laws pass (surface-carriers 9/9, gumball, overlay selection 3D), but the plugin workspace still has one peer error (`session_construction`, retirement) and two non-overlay editor_app failures (`live_visual_replay` size bound in 2D, `command_cost` refusal in 3D); the replica clobber in item 2 can recur, so recheck the 11 files before the wasm build.

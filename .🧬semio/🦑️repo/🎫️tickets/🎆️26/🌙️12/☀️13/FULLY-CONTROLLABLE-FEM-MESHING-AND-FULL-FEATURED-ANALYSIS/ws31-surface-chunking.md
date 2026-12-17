# ws31 - House surface faulted at `items 4098 > 4097`: chunk the scene carriers

## Root cause
- The cap is a deliberate framework budget: `SURFACE_RECONCILE_MAX_ITEMS = 4_097`
  (`🧰️framework/🔨️modules/🖱️ui/🧠️runtime/🧱️primitives/🚧️limits/🦀️.rs`), charged per whole surface by the reconciler.
- The FEM 3D windows built their world surface through `semio_s_fem_app_surface::world_3d_surface`, which always
  called `semio_plugin::scene_surface`. That publishes every lane (`meshes_json`, ...) INLINE as a paged text carrier
  inside one surface tree, so the item charge grows with the mesh bytes. After full lateral conformity the House
  boundary mesh (21 754 nodes, order 65 073) crossed the cap. An earlier fix only rounded digits (shrinking the
  payload); it did not remove the size dependence.
- The framework already has the real answer, `scene_surface_with_resources` (lane split into resource segments, only
  the page the renderer requests is resident), used by BIM. FEM never adopted it.

## Fix (no cap raised, no mesh coarsened)
`world_3d_surface(id, scene, name, resources: Option<&WindowResourceRequests>)` now takes the renderer's resource
requests: `Some` -> `scene_surface_with_resources` (chunked across resource pages, any size, bounded by one page
resident); `None` -> legacy inline (fixtures/hosts that never advertised the page receiver). The request is derived
once per body in the play app / viewer via `WindowResourceRequests::scene(view_state, body_key)` and threaded to
the Model window (`render_with_progress`), the Results window (`render`, `render_pending`, static/modal/buckling,
`failed`, scene builders) and the Viewer model window (`render`).

## Files
- `✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/🦀️.rs` (`world_3d_surface`)
- 3d: `✏️editor/🎭️modes/✏️edit/🪟️windows/🧱️model/🦀️.rs`, `.../📊️results/🦀️.rs`, `✏️editor/🖥️play-app/🦀️.rs`,
  `👁️viewer/🦀️.rs`, `👁️viewer/🎭️modes/👁️view/🪟️windows/🧱️model/🦀️.rs`
- Tests: new law in `.../🧱️model/🧪️tests/🔬️unit/🦀️.rs`; call sites updated in results unit tests, results
  `🎵️mode-wiring` test and the viewer model test.
- 2D plugin untouched (its own `render_with_progress`, no `world_3d_surface`).

## Test
`model_window::a_surface_above_the_item_cap_is_carried_in_resource_pages_and_round_trips`: pads the demo scene with a
~3 MB mesh, asserts the inline tree is more than 10x the nodes of the paged tree, that the meshes lane is split into
resource pages, that every resident page is <= one page of bytes, and that reading all pages back through
`WindowResourceReader` is byte-identical to `meshes_json`. Passed (debug).

## Results
- editor_app_2 targeted new test: 1 passed (debug)
- semio-s-artifact-fem-3d-scene: 10 passed
- semio-s-artifact-fem-3d-viewer: 6 passed
- semio-s-artifact-fem-3d-snapshot-tests: 46 passed
- semio-s-artifact-fem-3d-editor-visual-job (--release): 62 passed, 1 ignored
- semio-s-artifact-fem-3d-editor (--release, lane m9): lib 11, editor_app 128, editor_app_2 141 (incl. the new law), editor_live_cleanup 6, statik_pane_smoke 3 - all passed

## Side note
`✏️editor/🎮️commands/🕸️set-mesh-settings/🧪️tests/🔬️unit/🦀️.rs` (another workstream) called an undefined `demo()` and broke the
`editor_app_2` compile; I replaced that one call with the bundled demo snapshot loader to unblock the suite.

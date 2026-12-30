# WGPU component gumball audit

Lowpoly emits `gumballSelectionIds` and `componentTransform` in the Model scene selection JSON. Native `World3dSceneSelectionRecord` decodes the target keys and component IDs, but has no `componentTransform` member. The retained `WorldGumballPickCursor` chooses component mode from granularity, validates each target key against the interaction registry and captures it. `WorldInteractionAuthority` releases a non-live gesture to one bounded `WorldGumballCommitJob`; that job publishes one action with the mode, selected target IDs and delta. The Lowpoly retained command consumes authoritative interaction state. No native release test was run here.

Production native preview is incorrect for a component drag: `🎛️host/🎬️render/🦀️.rs` calls `retained_gumball_preview_model`, which resolves component targets to their owner instance and applies `gumball_preview_in_place` to the entire instance model matrix. Lowpoly does not request live dispatch. All source vertices therefore move during that preview. The separate `apply_gumball_preview` and `gumball_commit_action` functions in the bridge are testkit-only and are not the production path.

The bounded implementation crosses several owned contracts. Native `Mesh3dLease` exposes immutable schema/cursors and position, normal, index, vertex and edge data; `Mesh3dWriteToken` supports grant-bounded allocation, writes and updates only before sealing. `PreparedRenderUpload::Mesh` takes a complete sealed versioned lease. The native mesh schema currently has `VertexIds` but no edge-endpoint vertex-ID lane. The GPU uploader builds each `World3dVertex` from position, normal, color, UVs and tangent and discards vertex IDs; shader vertex inputs and `Instance3d` carry no component mask, and the shadow path separately transforms the full model. CPU overlay, pick and culling read the immutable lease and original bounds.

A complete route is: (1) admit the typed component mask and edge endpoint IDs through scene and native mesh codecs with bounded ownership; (2) add a per-gesture retained preview producer which clones the source mesh by bounded steps, maps selected IDs once, and updates only selected positions and incident normals against the world delta; (3) publish a versioned per-instance preview resource without modifying shared meshes, preserve it until commit receipt and retire on cancel/replacement; (4) make draw, shadows, overlays, pick and conservative bounds consume that same preview; (5) cover component move/rotate/scale, shared instances, cancel, one commit/undo and large-mesh progress against Three.js. A shader variant would additionally need a mask binding and normal update, plus matching CPU overlays/pick/bounds; existing vertex bindings do not supply one. No production edit was applied because neither route is a bounded local change and suppressing the incorrect matrix would eliminate immediate preview rather than fix it.


### Native component and endpoint intake

The Scene selection bridge now publishes `WorldGumballState.component_transform` with an instance ID and bounded sorted unique source vertex IDs. Snapshot replacement clears the value when absent. `Mesh3dSchema.edge_vertex_ids` counts the optional endpoint lane, and `Mesh3dField::EdgeVertexIds` is read by `Mesh3dLease::u32` in edge-position endpoint order. Inline geometry admission copies one ID per step; the existing native paged resource geometry and descriptor include the append-only lane. A nonempty lane must contain exactly twice as many IDs as edges.

The shared neutral component-selection fixture exercises face, edge and vertex selection decoding, clearing, and inline endpoint intake in the native host regression. The independent Three.js test verifies every fixture endpoint against its source vertex position; it passed via `repo tools exec bun -- test ./…/component-endpoint-provenance.test.ts` (run 20261227T064648015Z-12916-eh6fyt). Native test compilation and execution remain pending: the existing release is compiling and this task was instructed not to start a duplicate heavy job. This intake alone does not implement WGPU preview or GPU updates.


### Retained native preview preparation

The host now exposes fixed-page, grant-driven scans for selected render vertices and selected-incident triangles. Both retain original slot order, reject a changed selection revision, expose constant-time progress, and retire one page per granted turn. The fixture-backed native consumer is written but awaits the admitted native build. A standalone Rust shim compiles the actual cursor source and passed two tests covering 195 source vertices, 65 touched triangles, multiple pages, ordered output, selection revision and retirement (run 20261227T065606848Z-71086-wkf97d). This is only the first adjacency stage: a second pass must collect unchanged incident triangles for every affected neighboring vertex before area-weighted normals can be correct; transformed motion patches, conservative bounds, and GPU publication are also outstanding.


### Sparse normal and motion patches

The CPU owner now scans selected triangle adjacency and then retains all triangles incident to affected render vertices, including unchanged neighbor faces. Each absolute sample transforms selected points through instance model/world inverse, accumulates area-weighted normals from those retained triangles, emits ascending render-index patches, and grows conservative rest bounds around moved points. New samples can replace incomplete ones. Source vertex and triangle reads use one native mesh-arena lock each.

Memory uses 64-item data pages and 64-entry directory pages. With the 16 MiB native mesh owner ceiling, the maximum 64-bit top directory reservations are 1,368 bytes for vertices and 2,736 bytes for triangle pages; actual source-vertex pages fit within 4 KiB. The native frame bootstrap grant declares 65,536 bytes of capacity per full grant. Computation reports a separate advancement flag and does not claim retained-item copies.

The actual source compiled in the standalone Rust harness and passed sparse adjacency, world translation/rotation/scale, replacement, incremental retirement, multi-directory and maximum-schema 4 KiB grant checks (run 20261227T071612662Z-19102-lbfdb4). The same neutral fixture passed independent Three.js world-transform, full-normal and conservative-bounds checks (run 20261227T070716726Z-77985-6oufep). Native crate integration and WGPU rendering remain to be verified by the main build.


### Batched paid topology capture

Preparation now scans up to 64 source vertices or triangles per turn and copies each populated destination page as one contiguous retained item. The step reports its exact scanned work independently of retained allocations/copies so the host can debit both axes. With a one-item, 4 KiB grant, the 4,200-vertex / 1,400-triangle shim regression completed preparation in fewer than 256 retained items, maintained monotone progress, produced sorted sparse rows and retired the pages (run 20261227T072106382Z-38222-muzsck). These tests still use a lightweight native lease shim; the admitted full native build owns end-to-end verification.


### Prepared page producer review

The producer's receipt, status, demand, effect and upload types match the live Cargo crate roots; its page fixture and 64-row capacity match the prepared page type. The retained-effect preflight checks the combined receipt/page copy demand and row work before producing a page. No full crate compilation was run during the concurrent native build. The producer does not itself pin the mutable CPU sample revision/count between pages: the host must freeze that sample until the receipt completes or validate its version before every page. The receipt is born with a no-op wake, so the host must continue scheduling while acknowledgement or retirement is pending. Closing the observer does not itself invalidate acknowledgers already handed to the presenter; cancellation must be covered by an actual frame freshness guard or explicit shared invalidation. An apparent missing value-root export was disproved by checking the Cargo package's actual `📦️packages/🦀️rust/🦀️.rs` crate root, which re-exports these types.


### WGPU draw alias audit

The main, material and shadow GPU encoders all resolve exact `(mesh_key, version)` through `get_versioned`; prepared world draw ranges preserve both values. A sealed typed frame marker is required by the host's `has_mesh_request` retention, and the 256-slot marker array uses a checked length and `from_fn` initialization. `get_versioned` prefers previews, but the original upload path checks only its own original table, so a later original with the same key/version can be shadowed; current alias collision checking is per scene, not global.

The draw fixture used nonexistent `Mat4::IDENTITY` rather than `Mat4::identity()`. The live paint path retains a motion borrowing `state.gumball` across a later whole-`state` mutable overlay call and then reuses that motion, a likely Rust borrow conflict. Translucent draw sorting groups depth-adjacent instances into runs; alias splitting appends the preview to the end of the material list and uses `swap_remove`, so it can reorder translucent geometry. Preserve prefix/preview/suffix order. At audit time, GPU accepted-preview promotion, draw-use and unreferenced-retirement functions existed only as definitions; lifecycle wiring was in flight.


### Translucent preview depth ordering

Added `world/🧪️tests/🧫️fixtures/🎨️scene-shading/preview-depth.json`, a neutral fixture with three cases: exact accepted key/version changes the preview AABB center to a depth tied with two other instances; a different draw version and an unrelated preview key both retain the original bounds. All exact ties preserve producer order. The real host test calls `sort_world3d_translucent_material_draws_with_preview` on published original mesh leases.

A lightweight harness extracted and compiled the live production sort and projection functions in memory with a neutral registry/transform shim, and passed all fixture cases (run 20261227T080624168Z-19197-9bhuri). The independent Three.js `Box3`/`Matrix4` oracle passed the same three cases (run 20261227T080624171Z-19196-1xdvjt). The full native host integration test remains pending the existing admitted build.

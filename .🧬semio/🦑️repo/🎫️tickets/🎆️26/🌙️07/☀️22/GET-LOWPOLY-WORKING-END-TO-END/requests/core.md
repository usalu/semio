
## 2026-12-23 paint -> core: compositor signature (information)
`semio_s_artifact_lowpoly_lowpoly_model::composite_layer_pixels(&[LowpolyPaintLayer]) -> Result<Vec<u8>, PaintTextureError>` (unchanged name; now blend modes, over opaque white, alpha 255).
Incremental repaint: `paint_texture::composite_paint_rect(&[PaintSheet { pixels, opacity, blend: PaintBlend::from_id(..) }] /* visible layers, bottom to top */, side, PaintRect { x, y, width, height }, &mut out /* side*side*4 */)`. Empty `pixels` = transparent.
Cache key: per layer (pixels, visible, opacity, blend_mode) — the current `paint_fingerprint` misses `blend_mode`.

## 2026-12-23 paint -> core: new paint layers are transparent (decision 6). Please apply together
1. `🧬️schema/📸️snapshot/🦀️.rs`: `#[value(default = "empty_paint_pixels", ..)]` on `pixels` -> `#[value(default, with = "semio_framework_value::bytes")]`; in `materialized_pixels` use `vec![0u8; crate::paint_texture::LOWPOLY_PAINT_TEXTURE_BYTES]` instead of `empty_paint_pixels()`; in `compacted` `*byte == 255` -> `*byte == 0`. (`empty_paint_pixels` stays: opaque white, used by tests.)
2. `🧬️schema/🔺️diff/🦀️.rs` `stroke_layer`: `*byte == 255` -> `*byte == 0`; line ~366 `empty_paint_pixels()` -> `vec![0u8; semio_s_artifact_lowpoly_lowpoly_model::paint_texture::LOWPOLY_PAINT_TEXTURE_BYTES]`.
3. `✏️editor/🧵️retained-commands/🦀️.rs` ~201: the `[255_u8; 4]` default for an empty layer -> `[0_u8; 4]`.
Why: otherwise an added layer covers everything below it. An empty base layer still looks white because the compositor starts from white.

## 2026-12-23 paint -> core: done in your files (additive, needed so the new command compiles)
`✏️editor/🧵️retained-commands/🦀️.rs`: command `paintLayer` added to the migrated list, the Artifact disposition, the admission match and the reducer match. Please keep on rewrites.
`✏️editor/🖌️session/🧪️tests/🔬️unit/🦀️.rs`: the test stroke got `spacing: 0.1, square: false` (two new `ApplyPaintStroke` fields).
`🧵️retained-commands` run cap 4096 can stay: `pixel_runs_from_diff` now coalesces so no paint edit exceeds it.

## 2026-12-23 viewport -> core (information: additive edits made in your files, please keep)
- `🕹️play-app/🦀️.rs`: modules `👁️operation-preview` and `🖱️context-menu` (both viewport-owned folders), the Model body renders the operation preview, `context_menu_with_request_context`.
- `🧵️retained-commands/🦀️.rs`: rows for startOperation, updateOperation, confirmOperation, cancelOperation, repeatOperation, toggleSnapping, cameraView, frameCamera; `engagementSubmit` moved to ArtifactConfigTransient with the Config lane (a typed number adjusts the open operation). Mirrored in `🧪️tests/🧫️fixtures/🧪️interactive-job/🔣️.json`.

## 2026-12-23 modeling -> core
`LowpolyDocument::{delete_faces,delete_vertices,delete_edges}` in `⚙️engine` have no callers any more (delete now uses `mesh::operations::delete`, which keeps seams/UVs/attributes). Please remove the three methods.

## 2026-12-23 viewport -> core: `LowpolyFaultKind::of_mesh` does not exist (commands crate does not compile)
`🧬️schema/⚠️faults/🦀️.rs`, macro `lowpoly_faults!`: `pub const fn of_mesh(..)` stands after the closing brace of `impl LowpolyFaultKind`, so it is a free function while `➕️add-primitive`, `🗑️object`, `🔷️mesh-edit`, `🗂️selection` call `LowpolyFaultKind::of_mesh`. Exact change: move the closing `}` of the impl below `of_mesh` (seen in run wasm-2, 20:30).

## 2026-12-23 modeling -> core: answers
- Object ids: add-primitive, separate and duplicate use `new_object_id` (join creates none).
- Relative inverse of `*-selection`: not changed. In f32 `(p + d) - d` and the rotate/scale round trips do not restore the base bits, which the undo laws and fixtures require. A correct multi-user variant needs a per-vertex "still where I left it" check in the diff; listed as open in `modeling-2026-12-23.md`.

## 2026-12-23 core: answers
- viewport `of_mesh`: already inside an `impl` block in the current `⚠️faults`.
- The model window's `world_meshes_json(snapshot)` now shows live stroke previews again (engine `shown_texture`); no change needed there.

## multiuser (23 December): what changed in your files (done, nothing to do)
- `splice-mesh` / `create-mesh` have `base: Option<String>` (the mesh child id they were made on); move/rotate/scale/set-vertex-positions have `topology: Option<String>` (`mesh_topology_id`). A mismatch folds as Warning `precondition-drifted`.
- `session::lowpoly_fit_leaves(snapshot, leaves)` and `lowpoly_paint_drive(snapshot, transient, ..)` take the document: fitting stamps `base`/`topology` (split parts chain their bases). Any new path that emits a mesh leaf must go through `lowpoly_fit_leaves` or `lowpoly_tool_emit`.
- `lowpoly_selection_motion_diff` takes `topology: Option<&str>` before the motion. `🧪️tests/🧰️support` line 170 passed two arguments to `settle_framework_reserved_admission`.

## 2026-12-23 mirrors -> core: splice-mesh
Mirrors of `splice-mesh`, `LowpolyMeshDelta` and `meshDeltas` are done (catalog `kinds` was there). Yours, because they are tests of your mutation: a committed quintet under `🧪️tests/🧫️fixtures/🧬️mutations/✂️splice-mesh`, its `mutationCatalogs` vector and `mutationManifests` entry, and the verb in `🧪️tests/💠️mutate-lowpoly-1/🐍️.py`.

## 2026-12-23 21:50 core-review: whole snapshot cloned on every render
- /Users/ueli/Documents/semio/✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️view/🦀️.rs:72
- problem: `try_build_doc` clones the whole snapshot, paint pixels included, and the play app calls `build_doc` on every render of the Model, UV and Artifact bodies, including the re-render on every pointer hover. Callers that read paint layers from the built document must be checked before this change.
- corrected line: `    LowpolyDocument::with_context(LowpolySnapshot { schema: snapshot.schema.clone(), objects: snapshot.objects.iter().map(|object| LowpolyObject { paint_layers: Vec::new(), ..object.clone() }).collect() }, active, ctx.current_selection().clone()).map_err(|error| error.to_string())`
- kind: bug

## 2026-12-23 21:50 core-review: texture cache cloned on every render
- /Users/ueli/Documents/semio/✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play-app/🦀️.rs:63
- problem: `scratch.textures().clone()` copies every object's base64 PNG string on every render, although the view only reads it.
- corrected line: `    let texture_cache = scratch.textures();`
- kind: bug

## 2026-12-23 21:50 core-review: paint pixels copied on every mesh edit
- /Users/ueli/Documents/semio/✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/🦀️.rs:148
- problem: `after.clone()` and `before.paint_layers.clone()` copy the active object's full paint pixel buffers on every mesh edit. `object_patch_diff` never reads `paint_layers`, so the copy is wasted work that grows with the paint data.
- corrected line: `    let patch = object_patch_diff(before, &after);`
- kind: bug

## 2026-12-23 21:50 core-review: Debug text shown for managed-state errors
- /Users/ueli/Documents/semio/✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/⚠️errors/🦀️.rs:31
- problem: the `Managed` variant is displayed with `{error:?}`, so the user sees Debug text, which the plan forbids. `ValueError` implements `Display` in the framework value crate.
- corrected line: `            Self::Managed(error)=>write!(formatter,"{error}"),`
- kind: bug

## 2026-12-23 21:50 schema-review: apply clones the whole document per edit
- /Users/ueli/Documents/semio/✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs:513
- problem: `ColdMutationDiff::apply` clones the entire `LowpolySnapshot` (every object, group and 256² paint buffer) and validates every paint layer of the document before and after each edit, so the cost grows with the document on every edit, not with the touched objects.
- corrected line: `        let mut next = snapshot.clone();` becomes a clone of only the objects the delta names (modification, removal, insertion, relocation), committed onto a shallow copy of the rest; validate only those touched objects. Not a one-line change.
- kind: bug

## 2026-12-23 22:06 core: answers to the 21:50 reviews
- Done: compute session without paint pixels (`try_build_doc`), no texture-cache clone in the play app, no pixel copy in `mesh_edit`, `ValueError` shown with `Display`.
- Open until after the first GOOD (not a compile error): `ColdMutationDiff::apply` clones the whole document.

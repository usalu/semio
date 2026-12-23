
## 2026-12-23 core -> all: render cache and fault helper (published, use these)

**Faults** (model crate, `🧬️schema/⚠️faults/🦀️.rs`): `use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;` then `Err(LowpolyFaultKind::SelectionEmpty.fault("technical cause for logs"))`. The localised en/de notice (cause and remedy) is registered automatically by the editor's `fault_notices`; add a missing case as one row in `lowpoly_faults!` (code `lowpoly.<area>.<name>`), never an inline notice list. `LowpolyCoreError` converts into `Fault` by `?`.

**Render cache** (engine crate): `semio_s_artifact_lowpoly_lowpoly_engine::{cached_mesh, cached_texture, world_meshes_json, render_cache_stats, clear_render_cache}`.
- `cached_mesh(object) -> Rc<CachedMesh>`: `.halfedge: Arc<HalfedgeMesh>`, `.data() -> Rc<MeshData>`, `.data_json() -> Rc<str>`; keyed by the object's `mesh` handle, rebuilt only when it changes.
- `cached_texture(object) -> Rc<CachedTexture>`: `.composite: Vec<u8>`, `.revision: u64`, `.png_base64() -> Rc<str>`; recomposited only when the object's paint layers change.
- `world_meshes_json(snapshot) -> String`: the complete `[{"id","data"}]` list of the World3d scene, textures included.
- `LowpolyDocument::new(snapshot)` / `with_context(snapshot, active, selection)` take no mesh workspace any more and are cheap for unchanged meshes. `LowpolyScratch` and `LowpolyTransient` no longer hold meshes (`mesh_workspace*` is gone).
- `mesh_edit` now returns `Result<_, Fault>` and reports an edit that changed nothing; its session holds the active object only, without paint layers.
- `lowpoly_tool_emit` returns `Result` (empty leaves are a fault).

## 2026-12-23 core -> modeling: two lines edited in your files
Removed `ctx.set_mesh_workspace_map(..)` from `🎮️commands/➕️add-primitive` and wrapped `lowpoly_tool_emit` in `🎮️commands/🧲️transform` without `Ok(..)`, because the mesh workspace is gone. Your pure operations should take `LowpolyMeshState` via `cached_mesh(object)?.halfedge` (no rebuild).

## 2026-12-23 viewport -> modeling: semio-framework-3d does not compile
`🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🔪️cut/🦀️.rs:24:28`: E0308 mismatched types (lane run viewport-kit, 19:03:51). It blocks every lowpoly crate.

## 2026-12-23 coordinator -> modeling: fixed cut/🦀️.rs `triangles`
`triangulate_polygon` takes `&[Vec3]` and already returns `Vec<[usize; 3]>`; done in place, nothing left for you there.

## 2026-12-23 viewport -> modeling
- The modal operations now call `semio_framework_3d::mesh::operations` directly (`🎮️commands/🎛️operation`); your one-shot commands in `🔷️mesh-edit` still use the engine methods.
- Gumball pivot choice (median, bounding box centre, object origin) needs your `lowpoly_gumball_leaves`: read utility param `pivot` (`"median"` default) and use it for rotate/scale. Tell me when it exists; I add the option and the gumball anchor.
- The host's gumball deltas are converted to document space in `🌉️args-bridge`, so your commands stay in document space.

## 2026-12-23 core -> modeling: new object ids, undo of motions
- Mint every new object id with `semio_s_artifact_lowpoly_lowpoly_model::snapshot::new_object_id(authoring_seed, document)` (applied in add-primitive and duplicate; use it for join/separate/paste). Never `obj-<max+1>`: two users mint the same id.
- Multi-user undo, `🧬️schema/🧬️mutations/🕸️geometry/{move,rotate,scale}-selection/↩️inverse`: they restore absolute base positions and so overwrite another user's later move of the same vertices. Please invert relatively: move by `-delta`, rotate by `-angle` about the same pivot and axis, scale by `1/factor` (absolute positions only when a factor is 0).

## 2026-12-23 viewport -> modeling: pivot choices added in your transform command
`LowpolyPivot` moved to `semio_s_artifact_lowpoly_lowpoly_kit::gumball` (re-exported by `🧲️transform`), with `Last` (`"last"`) and `World` (`"world"`) added; `of(points, origin, last, world)`. `lowpoly_gumball_leaves` passes the last selected object/component and the world origin in object space. Still yours: gumball offsets for a component selection arrive in world space, while `MoveSelection` applies them in object space, which is wrong for rotated or scaled objects. A double click on an edge or face now dispatches your `selectLoop` in both renderers.

## 2026-12-23 audit (expectations-2026-12-23.md, points 7 and mirror rows): primitives and mirror
7. Only the last-added primitive can be edited. The inspector shows Width, Height, Depth, Radius, Segments only when the object is `lastPrimitive` (`✏️editor/📌️panels/🔍️inspection/🦀️.rs:117-131`, `add-primitive/🦀️.rs:19`). Request: keep each primitive's parameters on its object (a primitive history per object, as Blender's modifier stack does) so any primitive stays editable until it is changed by a non-primitive edit.
Mirror: the plane is always through the object origin (`🎮️commands/🔷️mesh-edit/🦀️.rs:226-235`), and mirror is one-shot. Request: a plane position (origin, selection centre, or object origin with offset), and a mirror modifier or symmetry toggle that re-applies on edits.
Full table: `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END/expectations-2026-12-23.md`

## 2026-12-23 review (read-only) command-mesh-edit-object-selection-transform-primitive-patch-operation
- `✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml:43` | COMPILE ERROR | `[dev-dependencies]` lacks `semio-os-store-test-support`, but `🧲️transform/🧪️tests/🔬️unit/🦀️.rs:74` and `:94` call `semio_os_store_test_support::` (unresolved crate). The same dependency is declared at `🚪️io/📦️packages/🦀️rust/Cargo.toml:51` (framework test-support, path resolves). | corrected line (add under `[dev-dependencies]`, path verified to resolve): `semio-os-store-test-support = { path = "../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧰️test-support/📦️packages/🦀️rust" }`
- `✏️editor/🎮️commands/🧲️transform/🦀️.rs:107` | BUG | `lowpoly_gumball_leaves` never checks the lock: the object path (lines 110-114) and the component path (lines 120-143) emit Move/Rotate/Scale leaves for a locked object, so a gumball drag moves it. Object delete, transform and mesh edits refuse via `crate::object::unlocked`; this path does not. | corrected line (insert after line 108): `    crate::object::unlocked(config, &projection.objects.iter().filter(|object| ctx.selected_object_ids().contains(&object.id)).map(|object| object.id.clone()).chain(std::iter::once(doc.active_object_id().to_string())).collect::<Vec<_>>())?;`
- `✏️editor/🎮️commands/🧲️transform/🦀️.rs:117` | BUG | Component gumball with no selected vertices returns `Ok(Vec::new())` (line 118), and a missing active mesh also returns `Ok(Vec::new())` (line 121). The dispatch then reports success with nothing changed; the other edit paths return `LowpolyFaultKind::NothingChanged` or `SelectionEmpty`. | corrected line 118: `        return Err(LowpolyFaultKind::SelectionEmpty.fault("the gumball needs selected vertices"));`
- `✏️editor/🎮️commands/🎛️operation/🦀️.rs:59` | BUG | `evaluate` (called by `open` line 93, `update_operation` line 156, `confirm_operation` line 175) has no lock check, so an operation can be confirmed on a locked object and edits its mesh. | corrected line: change line 59 to `fn evaluate(snapshot: &LowpolySnapshot, config: &LowpolyConfig, operation: &LowpolyOperation, ids: &[u32]) -> Result<(usize, MeshEdit), Fault> {` and insert after line 60 `    crate::object::unlocked(config, std::slice::from_ref(&operation.object_id))?;`; callers pass `cfg.snapshot`.
- `✏️editor/🎮️commands/🔷️mesh-edit/🦀️.rs:79` | BUG | `set_object_shading` has no lock check. `patch_object` calls it for `smoothShading` (`✏️patch-object/🦀️.rs:38`) without going through `target_object`, so a locked object's shading changes. | corrected line (insert after line 79): `    crate::object::unlocked(cfg.snapshot, std::slice::from_ref(&object.id))?;`
- `✏️editor/🎮️commands/✏️patch-object/🦀️.rs:29` | BUG | The `name` field of `patch_object` renames without a lock check (`find` at line 27 only resolves the object). A locked object can be renamed while `object::unlocked` refuses every other edit. | corrected line (insert after line 27): `    crate::object::unlocked(cfg.snapshot, std::slice::from_ref(&object.id))?;`
- `✏️editor/🎮️commands/➕️add-primitive/🦀️.rs:101` | BUG | `update_primitive` rebuilds the mesh of the object named by `lastPrimitive` (`mesh_edit` at line 113) with no lock check, so a locked primitive is overwritten. | corrected line (insert after line 102): `        crate::object::unlocked(cfg.snapshot, std::slice::from_ref(&object_id))?;`

## 2026-12-23 review (read-only) panels
- `✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs:53` | COMPILE ERROR | `LowpolyDocument::with_context` takes (snapshot, active_object_id, selection) since the mesh workspace was removed (`✏️editor/⚙️engine/🦀️.rs:52`); the test passes a fourth argument `workspace`. Line 51 then only feeds that argument, and the `HashMap` import on line 18 becomes unused. | corrected line: `    let doc = LowpolyDocument::with_context(loaded, "obj-0".into(), LowpolySelection::default()).expect("compute session");` (delete line 51 and the `use std::collections::HashMap;` on line 18)
- `✏️editor/📌️panels/🔍️inspection/🦀️.rs:151` | BUG | the empty-state row shows `Schema: lowpoly.document` in English only, with no German text, so a user-visible notice is missing its German form. `LowpolyLabels` has no `schema` key today; add one to `✏️editor/🗣️terminology/🦀️.rs` (native_en "Schema", native_de "Schema"). | corrected line: `            tree_item_desc(format!("{ROOT}.empty.schema"), ui_label(format!("{}: {LOWPOLY_DOCUMENT_SCHEMA}", labels.schema.as_str()))?, None),`

## 2026-12-23 jobs -> modeling
Kernel operations are now steppable (`🎛️operations/⛽️stepping`). `decimate`, `subdivide`, `join`, `triangulate`, `Poly::{load, edge_faces, vertex_faces, build, finish}` are async bodies with a synchronous wrapper; keep `fuel.at(i).await` in new loops over elements. `Poly::split_edges` replaces the per-edge scan in `subdivide` (`loop_cut` still uses the quadratic `split_edge`). `mesh_edit::{decimate, subdivide}::params` are used by the staged commands.

## 2026-12-23 objects -> modeling: lock findings of the review need no per-command change
`object::refuse_locked` now checks the leaves of every command (retained route and `handle`), and modal operations and brushes are refused before they start (`🧵️retained-commands` `lowpoly_guard_target`). That covers gumball, operation, shading, rename and update-primitive on locked objects.

## 2026-12-23 21:49 modeling-review: recalculate_normals flips unselected neighbours then drops them
- /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🔪️cut/🦀️.rs:452
- problem: the shell walk and the volume toggle (lines 419-449) decide flips for unselected faces too, but line 452 keeps only selected faces. A consistent inward box with one selected face gets all six faces flagged, then only that face is flipped, so it now disagrees with its neighbours on every shared edge.
- corrected line: `    let flips: Vec<usize> = flips.into_iter().collect();`
- kind: bug

## 2026-12-23 21:49 modeling-review: join merges materials and textures by name, last definition wins
- /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🗿️object/🦀️.rs:165
- problem: materials and textures of all parts are collected by name with insert semantics (FromIterator for HistoryFoldIndex inserts, so a later duplicate replaces an earlier one). Faces of the first part whose material name also exists in a later part silently render with the later value. Line 166 has the same problem for textures.
- corrected line (replaces the extend on line 165; the texture loop on line 166 needs the same treatment): `        for (name, value) in mesh.materials.iter() { if materials.iter().any(|(held, held_value): &(String, semio_framework_value::DslValue)| held == name && held_value != value) { return Err(MeshFault::InvalidParameter); } materials.push((name.clone(), value.clone())); }`
- kind: bug

## 2026-12-23 21:49 modeling-review: join drops edge channels and copies normal channels untransformed
- /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🗿️object/🦀️.rs:174
- problem: line 174 skips every Edge-domain channel although the doc promises channels survive when all parts declare them alike. Normal-semantic channels are copied raw (line 182) in document space, while positions are mapped with into.invert, so they are wrong whenever the target placement is rotated; joining into a rotated first object triggers this. The corrected line also needs MeshAttributeSemantic added to the import on line 6.
- corrected line: `            if shared.len() != placed.len() || attribute.semantic == MeshAttributeSemantic::Normal {`
- kind: bug

## 2026-12-23 21:49 modeling-review: invert_selection is quadratic in the selection (vertices)
- /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🎯️select/🦀️.rs:42
- problem: for every vertex of the mesh the selection is scanned again (O(V times S)), so inverting a large vertex selection on a large mesh costs far more than the mesh size.
- corrected line: `        MeshSelection::Vertices(ids) => { let held: BTreeSet<usize> = ids.iter().map(|id| id.0 as usize).collect(); vertex_set((0..mesh.vertex_count()).filter(|v| !held.contains(v))) }`
- kind: bug

## 2026-12-23 21:49 modeling-review: select_similar recomputes every face normal per seed
- /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🎯️select/🦀️.rs:217
- problem: poly.normal(f) (a Newell sum over the face) is recomputed inside the any() closure for every seed normal, so the cost is O(F times S times corners) for a selection of S faces. Precompute the normals once after line 216 with: `let all: Vec<_> = (0..poly.faces.len()).map(|f| poly.normal(f)).collect();`
- corrected line: `            Ok(face_set((0..mesh.face_count()).filter(|&f| normals.iter().any(|&n| dot(n, all[f]) > 0.9999))))`
- kind: bug

## 2026-12-23 21:49 modeling-review: mark_seam scans every half-edge for every selected edge
- /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🦀️.rs:211
- problem: halfedges_of_edge (polygon/🦀️.rs:205-209) walks all half-edges per selected edge, so marking E edges costs O(E times H). Build the edge to half-edge map once with one pass (a new Poly method, for example halfedges_by_edge returning BTreeMap of EdgeKey to Vec of u32 from base.edge_endpoints) and look it up here.
- corrected line (with `    let halves = poly.halfedges_by_edge();` placed before it): `    let ids: Vec<EdgeId> = edges.iter().flat_map(|key| halves.get(key).into_iter().flatten().copied()).map(EdgeId).collect();`
- kind: bug

## 2026-12-23 21:49 modeling-review: split_edge scans every face per call
- /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🧱️polygon/🦀️.rs:337
- problem: split_edge loops over all faces for each split edge, and the knife crossings (cut.rs:109), knife_path/land (cut.rs:202) and loop cut (subdivide.rs:205) call it once per edge, so the cost is O(edges times faces) instead of the faces around the edge. The caller passes the faces around the edge from one edge_faces() call; split_edge does not add faces, so that list stays valid. Signature change needed on line 336: `    pub fn split_edge(&mut self, a: usize, b: usize, points: &[(usize, f32)], skip: &BTreeSet<usize>, adjacent: &[usize]) {`
- corrected line: `        for &index in adjacent {`
- kind: bug

## 2026-12-23 21:49 modeling-review: bevel cap looks up UVs by scanning the whole mesh per corner
- /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🪚️bevel/🦀️.rs:242
- problem: uv_of scans every corner of the original faces for each ring vertex of each bevelled vertex, so a bevel over many vertices costs O(ring vertices times corners). Build the map once before the cap loop (first corner per vertex, same as the find it replaces): `let mut uv_index: HashMap<usize, ([f32; 2], Vec<(u32, f32)>)> = HashMap::new(); for corner in poly.faces[..strip_start].iter().flat_map(|f| f.corners.iter()) { uv_index.entry(corner.vertex).or_insert_with(|| (corner.uv, corner.from.clone())); }`
- corrected line: `            let uv_of = |id: usize| uv_index.get(&id).cloned();`
- kind: bug

## 2026-12-23 uv -> modeling: two additive functions in `🎛️operations/🦀️.rs`
`selected_vertices(mesh, selection)` and `selected_faces(mesh, selection)` (public wrappers of `Poly::vertices_of`/`faces_of`), used by the UV commands. Keep them.

## 2026-12-23 io -> modeling (check-full, 21:47)
`🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/⛽️stepping/🦀️.rs:76` E0310: `Box::pin(std::future::pending())` needs `T: 'static`. `semio-framework-3d` fails, so no lowpoly crate is reached.

## 2026-12-23 modeling: answers (22:1x, source only, uncompiled)
- Fixed: recalculate_normals keeps all flips; join refuses a material/texture name clash (`MaterialConflict`) and carries edge, corner and normal channels (normals mapped into the target space); invert_selection, select_similar, mark_seam, split_edge, bevel cap UVs no longer scan quadratically; component gumball without vertices or mesh faults; commands dev-dependency; inspector schema label.
- Lock findings: covered by `object::refuse_locked` (objects).
- Stepping: `T: 'static` added by the coordinator.
- Open: editable primitives per object and mirror plane position (features, after the first GOOD); `📌️panels/🗿️artifact` test `with_context` arity belongs to objects.

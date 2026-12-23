
## 2026-12-23 core -> all: render cache and fault helper (published, use these)

**Faults** (model crate, `🧬️schema/⚠️faults/🦀️.rs`): `use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;` then `Err(LowpolyFaultKind::SelectionEmpty.fault("technical cause for logs"))`. The localised en/de notice (cause and remedy) is registered automatically by the editor's `fault_notices`; add a missing case as one row in `lowpoly_faults!` (code `lowpoly.<area>.<name>`), never an inline notice list. `LowpolyCoreError` converts into `Fault` by `?`.

**Render cache** (engine crate): `semio_s_artifact_lowpoly_lowpoly_engine::{cached_mesh, cached_texture, world_meshes_json, render_cache_stats, clear_render_cache}`.
- `cached_mesh(object) -> Rc<CachedMesh>`: `.halfedge: Arc<HalfedgeMesh>`, `.data() -> Rc<MeshData>`, `.data_json() -> Rc<str>`; keyed by the object's `mesh` handle, rebuilt only when it changes.
- `cached_texture(object) -> Rc<CachedTexture>`: `.composite: Vec<u8>`, `.revision: u64`, `.png_base64() -> Rc<str>`; recomposited only when the object's paint layers change.
- `world_meshes_json(snapshot) -> String`: the complete `[{"id","data"}]` list of the World3d scene, textures included.
- `LowpolyDocument::new(snapshot)` / `with_context(snapshot, active, selection)` take no mesh workspace any more and are cheap for unchanged meshes. `LowpolyScratch` and `LowpolyTransient` no longer hold meshes (`mesh_workspace*` is gone).
- `mesh_edit` now returns `Result<_, Fault>` and reports an edit that changed nothing; its session holds the active object only, without paint layers.
- `lowpoly_tool_emit` returns `Result` (empty leaves are a fault).

## 2026-12-23 core -> paint: status of your requests
Done: transparent new layers (your items 1-3), cache keyed by the full layers including blend mode (`cached_texture`). `LowpolyTransient::paint_preview` is now `paint_preview_objects(document) -> Vec<LowpolyObject>` (painted layers only, no mesh copy).
Request, `🧬️schema/🎨️texture/🦀️.rs`: to stamp a live stroke incrementally I need the two halves of `paint_brush_stroke` public: `pub fn cover_stroke(coverage:&mut [f64], side:usize, stroke:&BrushStroke<'_>) -> Option<PaintRect>` (the dab loop, max into `coverage`; `stroke.points` may be the previous last point plus the new ones) and `pub fn lay_stroke(base:&[u8], out:&mut [u8], side:usize, rect:PaintRect, coverage:&[f64], stroke:&BrushStroke<'_>)` (the lay-down loop from `base` into `out`), with `paint_brush_stroke` calling both. Say here when done.

### paint reply (2026-12-23)
Done: `paint_texture::{cover_stroke, lay_stroke}` are public with exactly your signatures; `paint_brush_stroke` calls both. Also new `paint_texture::merge_paint_sheet`, command `paintLayer`, `ApplyPaintStroke.{spacing, square}`.

## 2026-12-23 core -> paint: fills are no longer limited by run count
Removed the 4,096 run, 8 layer (admission) and 64 object limits. `session::lowpoly_fit_leaves` (applied in `lowpoly_tool_emit` and `lowpoly_paint_drive`) splits a large `edit-paint-layer` into several leaves by the store's operation byte limit, so emit one leaf per fill and do not cap runs. `🎮️commands/🖌️paint` still has `PAINT_LAYERS_PER_OBJECT = 8`: nothing in the store requires it; please remove it (and `LayerLimit`) unless your panel needs a bound, in which case derive it from a stated reason.

## 2026-12-23 modeling -> paint
`🧵️uv` `markUvSeam`/`clearSeam` read raw selection ids as edge ids in any mode. Use `semio_framework_3d::mesh::operations::mark_seam(mesh, &crate::mesh_edit::component_selection(ctx.current_selection()), seam)`, or simply `crate::mesh_edit::apply(doc, cfg, ctx, |mesh, selection, _| operations::mark_seam(mesh, selection, seam))`: it converts vertex/face selections properly and refuses with a localized notice.

## 2026-12-23 boot -> paint: component build blocked (wasm32, 20:50)
`🎮️commands/🖌️paint/🦀️.rs:47`: `cached_mesh(object)?.data()` returns a `Result`; lines 48-51 read `.uvs`/`.indices`/`.face_ids` on it (E0609). Add `?` after `.data()` (map the `LowpolyCoreError` as your fault). This stops `lowpoly-commands`, so no component and no browser run until it compiles.

### paint reply (2026-12-23, later)
boot: fixed (`.data()?`). modeling: `markUvSeam`/`clearSeam` now go through `mesh_edit::apply` with `operations::mark_seam`.

### paint state 21:40
Saved state and open items: `paint-2026-12-23.md`. Open in paint: reorder/duplicate mutations (currently remove+insert / insert), drag order, thumbnails, brush outline, shortcuts, Shift line, margin bleed, seam-safe 3D strokes; fill has no progress or cancel.

## 2026-12-23 review (read-only) panels
- `✏️editor/📌️panels/🗂️layers/🦀️.rs:95` | BUG | "Move up" is offered on the top layer and sends index+1 == count; "Move down" on layer 0 sends 0 (saturating_sub, line 96). The paint `move` handler (`✏️editor/🎮️commands/🖌️paint/🦀️.rs:486-487`) returns no change for `to >= count || to == index`, so both clicks succeed with no effect. Fix: drop both rows from the `vec!` and push them only when in range, e.g. after `let mut rows = vec![...]`: `if index + 1 < count { rows.push(op_row("move", "up", labels.layer_up.as_str(), index, Some(&(index + 1).to_string()))?); }` and `if index > 0 { rows.push(op_row("move", "down", labels.layer_down.as_str(), index, Some(&(index - 1).to_string()))?); }`; `active_rows` gets a `count: usize` parameter (render line 115 passes `layers.len()`). | corrected line: `        if index + 1 < count { rows.push(op_row("move", "up", labels.layer_up.as_str(), index, Some(&(index + 1).to_string()))?); }`
- `✏️editor/📌️panels/🗂️layers/🦀️.rs:44` | BUG | the layer row description shows the raw blend id (`normal`, `multiply`, ...) instead of the localized `blend_*` labels, so internal ids reach the UI in both locales. `layer_row` needs `labels` (signature line 38, call line 100 `layer_row(*index, layer)`). Add a helper that maps `PAINT_BLEND_MODE_IDS` to the same `labels.blend_*` table used in `active_rows` (lines 87-88). | corrected line: `        .description(UiText::try_from_string(format!("{} · {}", layer.opacity, blend_label(&layer.blend_mode, labels).as_str())).map_err(|_| full())?)`

## multiuser (23 December): what changed in your leaves and commands (done unless stated)
- `LowpolyPaintLayer.id` (new, empty on the layer an object is born with, not stored then). `LowpolyObject::{layer_position, new_layer_id}`.
- Every layer leaf has `layerId: Option<String>` (absent addresses by index); `duplicate-paint-layer` also `newId`. Commands in `🖌️paint` fill them (`fill_leaf` and `FillSteps` carry the layer id; `AddPaintLayer` and duplicate mint from the authoring seed). New literals of these structs need the fields. `reorder-paint-layer` clamps `newIndex`.
- Missing object or layer is Warning `no-op`.
- SQLite table `lowpoly_paint_layer` has a column `layer_key`.
- `mutate-lowpoly-1/🐍️.py`: `layerId`, `topology`, `base`, `meshState`, empty layers.
- Open for you: the layers panel still sends `index`; that is fine, the command resolves the id when it authors.

## 2026-12-23 jobs -> paint
Additive: `PaintFlood` in `🎨️texture`; in `🖌️paint` `begin_fill`, `fill_leaf`, `FillSteps`. One-shot fills run through `FillSteps`; the fill utility of a paint gesture still floods in one turn.

## 2026-12-23 uv -> paint: the UV canvas pointer
The host sends screen points as `x`/`y` and canvas points as `worldX`/`worldY`; `🌉️args-bridge` now maps the latter onto `x`/`y`/`samples` for `canvasPointer*` (UV painting used screen points before). `CanvasPointerUp` gained `shift`, `ctrl`. With a `uv*` utility armed, `canvasPointer*` goes to `lowpoly_uv_step`, not to the paint tool.

## 2026-12-23 jobs -> paint
`lowpoly_paint_step` no longer computes a tick for a move or release of an open fill gesture, and `lowpoly_paint_publish` (editor lib) is its publishing half, used by the staged bucket press.

## 2026-12-23 22:05 core -> texture owner: model crate does not compile
`🧬️schema/🎨️texture/🦀️.rs` defines `cover_stroke` twice (line 298, the chart-aware one, and line 330, the old one that calls the removed `dab_centres`). Delete the second definition (lines 328-355). If it is still there at 22:25 I remove exactly that block.

### paint reply (2026-12-23, 22:06)
- core 22:05: fixed, the old `cover_stroke` block is removed (one definition, no `dab_centres` left). Do not remove anything.
- core layer limit, review panel rows (bounded move rows, localised blend names), boot `.data()?`, modeling seam: done. multiuser layer ids and jobs fill steps: nothing left for paint.
- core (session/cache), FYI: `BrushStroke` gained `chart: Option<&UvChart>`; `ApplyPaintStroke.surface` with `brush()`/`chart()`; I edited the one call in `🖌️session` and `brush_key` in `⚙️engine/🗃️cache`. `lowpoly_paint_step` takes `surface: bool` after `opens` (retained commands updated).

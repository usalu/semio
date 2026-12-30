# Lowpoly robustness fixes (follow-up to the audit of 2026-12-23)

S = `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any`, E = `S/✏️editor`.
Shared language-neutral fixture: `S/🧪️tests/🧫️fixtures/🛡️robustness/🔣️.json`; every Rust test below reads it.

## Status: code and tests written, NOTHING COMPILED OR RUN
- rob-check1/2: framework `semio-framework-kernel-json` did not match `Effect::ClipboardWriteFromOperation` in the fleet copy of the kernel (coordinator stopped run 2).
- rob-check3 (check of 8 packages): failed in `commands/🧲️transform` (E/🎮️commands/🧲️transform/🦀️.rs:20 imports `semio_s_artifact_lowpoly_lowpoly_engine`, but its `📦️packages/🦀️rust/Cargo.toml` has no such dependency). That is the snapping worker's in-flight change, not mine. It blocks `commands` and `editor`.
- rob-test1 (model, mut-paint, engine tests): refused by the lane's disk guard, "only 16 GiB free" (< 18). I did not override it.
Nothing else was reported by rustc for my edits, because the build never reached them except the engine/model/io/diff crates, which produced no error in rob-check3.

## Items
1. Texture side: CONFIRMED. `validate_paint_pixels` sized `side*side*4` from any u32, and an empty layer passed, so `materialized_pixels` would later allocate it (wrap in release). Fix: `paint_texture::checked_side` (allowed list only), used by `validate_paint_pixels`, `texture_side()` (falls back to 256, never sizes a buffer from a bad value) and the patch check in `🔺️diff`. All importers (JSON, text, sqlite, binary) already call `validate_paint_pixels`. Test: `a_declared_texture_side_outside_the_allowed_sizes_is_refused` (model, via JSON decode).
2. Add-primitive segments/rings: DROPPED, guarded. `operations::primitive` refuses segments or rings > 256, box/plane > 64, ico > 5 and > MAXIMUM_FACES; both add and update call it. Pin test only: `the_primitive_builder_refuses_unbounded_resolutions` (editor unit).
3. Operation preview: PARTLY CONFIRMED. The kernel run is already cached (`commands/🎛️operation::evaluate`, `FINISHED`, counter `kernel_runs`). Not cached: `preview()` clones the whole document, clones the mesh and hashes it (`managed_mesh_child_handle`) on every hover render. Fix: `operation_preview::evaluated` keeps the last result keyed by operation, effective ids and the new `LowpolySnapshot::structure_revision` (objects, groups, mesh handles, transforms, layer settings; not pixels). Counter `evaluations()` counts `preview()` calls. Test: `a_preview_runs_the_operation_once_per_operation_selection_and_revision` (before: one per render, i.e. 5 and 5; after: 1 and 3). Limit: a change of paint pixels alone does not renew the held preview document (the texture comes from the texture cache).
4. Paint ticks: PARTLY CONFIRMED, NOT FIXED structurally.
   - Incremental stroke path already encodes only touched PNG tiles (existing test `a_later_tick_encodes_only_around_the_brush`).
   - Still true: per tick one full-buffer `==` of the layer stack (also in `cached_texture` for every object per render), one full base64 `Arc<str>` copy (`recomposite`), fill/second-window previews recomposite and re-encode fully whenever their leaf changes, `uv_preview` clones the document per pointer move (`apply_mutation` clones).
   - Removing these needs a per-layer content revision in the schema, a delta channel for the texture text and structurally shared snapshots. Pointer-address shortcuts are unsound (in-place mutation, address reuse), so I did not add them.
   - Done here: nothing measured changes for 4 beyond item 8's error report. No before/after numbers.
5. Objects without a mesh child id never cached: CONFIRMED. Fix: `mesh_revision` in `⚙️engine/🗃️cache` computes the same content address from the state; `cached_chart` uses it too. Test: fixture steps `drop-handle` / `render-again` in `⚙️engine/🗃️cache/🧪️tests/🔣️.json` (expect 0 rebuilds; before: 1 mesh build + tessellation each render).
6. Brush radius: PARTLY CONFIRMED. The kernel clamps to the texture side, so no crash, but the payload accepted any finite radius and history replayed a hidden clamp. Fix: `invariant_violation` refuses radius > `LOWPOLY_PAINT_MAX_BRUSH_RADIUS` (1024). Tests: `a_radius_within…` / `a_radius_beyond…` (mut-paint).
7. OBJ import ignores fuel: CONFIRMED. Fix: `ObjDecoder` (resumable `decode_obj`, stdio obj `🗃️natural`), `SceneJob` (stepped scene build, obj deserializer), `exchange::ImportReader` (4096 lines or faces per fuel unit, progress, phases), used by the staged `Import` with a new progress text "Building objects / Objekte werden aufgebaut". Other formats (PLY, STL, glTF, DXF, DWG, JSON, ZIP) and `SceneJob::finish` still run as one step: UNFINISHED. Tests: `a_large_obj_import_takes_many_turns_of_bounded_fuel` (turns counted; before: 2), `the_stepped_reader_reads_what_the_whole_reader_reads` (cross-check against `read_import`).
8. Silent errors: CONFIRMED both.
   - Cut: `cut_emit` swallowed the failure after the copy had changed the clipboard. Fix: `clipboard::cut_fragment` runs the removal first, so the copy is refused with the removal; `cut_emit` now emits a `Notify` instead of an empty edit. Test `a_cut_the_kernel_refuses_is_refused_with_its_copy`; the fixture `cuts` expectations (`all` faces and an out-of-range face as refused) are guesses until the test runs and may need adjusting to what the kernel really does.
   - Texture: `refresh_texture_cache` now returns the failed object ids; the model and UV bodies show a localized line (`failed_texture`, en/de). Test `a_texture_that_cannot_be_built_is_reported` (view lib).
9. Overflows: 
   - `new_object_id`: CONFIRMED (u32 `+ 1` panics in debug at obj-4294967295). Now u64 with saturation and a content-address fallback. Test `object_ids_count_past_the_largest_serials`.
   - Mesh non-finite: PARTLY. Positions and UVs were already checked; normals and attribute floats were not. `check_topology` now checks both. Test `a_mesh_with_a_non_finite_normal_or_attribute_is_refused`.
   - Pixel-run offset: theoretical only (needs a 4 GiB buffer, impossible once item 1 holds); `pixel_runs_from_diff` now caps its range instead of wrapping. Test `pixel_runs_name_the_offset_of_the_changed_pixels`. The line the audit named in the paint command does not do that cast.

## Tests to run once the lane can build (all through stage-cargo.sh)
- `-p semio-s-artifact-lowpoly-lowpoly-model --test lowpoly_model_unit`
- `-p semio-s-artifact-lowpoly-lowpoly-mut-paint --test lowpoly_paint_mutations`
- `-p semio-s-artifact-lowpoly-lowpoly-engine --lib`
- `-p semio-s-artifact-lowpoly-lowpoly-view --lib` (session test)
- `-p semio-s-artifact-lowpoly-lowpoly-editor --lib operation_preview` and `--test lowpoly_editor_unit --test lowpoly_commands_staged --test lowpoly_commands_object`
- Also the stdio obj crate tests (decoder refactor).
Not done: MCP `ticket_close` (the ticket belongs to the coordinator).

# STEP round trip loses the Cut (edited-roundtrip), static analysis 2026-12-05

Status: root cause NOT yet proven. The host was wedged (no compiler), so everything below is read from source; all code and tests added in this pass are UNCOMPILED and UNRUN.

## Symptom
`edited-roundtrip`: after one Generic Saw Cut, OBJ, STL and GLB reload with volume 0.9875; STEP reloads with volume 1 (`process3d.step` 9061 bytes).

## Path traced (all paths are under `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/`)
Export (`🚪️io/🦀️.rs` `export_process3d_model`, called by `✏️editor/🎮️commands/📤️media/🦀️.rs` with the same `resolved_up_to` for every format):
- GLB: `processed_mesh` (preview replay memo, tessellation of the processed handle) then `GlbExporter`.
- OBJ/STL/STEP: one fresh `ProcessKernelReplay`, `replay_process` returns the handle of the processed solid (stock, then `kernel.cut` per enabled step), then `SolidExporter::export(kernel, [handle], tol)`.
- OBJ: `Brep::export_obj_sync` takes `native.solid_id(handle)` and tessellates `native.body`; STEP: `export_step_with_length_prefix` takes `kernel.geometry_solid(handle)` (same `solid_id`) and writes `kernel.representation()` through `write_step_with_length_prefix` (prefix `$`, metres). Both therefore receive the same SolidId. The export side does not serialize the authored stock: this candidate is ruled out by source.
Import (`import_process3d_model`): STEP text, `step_length_in_metres` (scale), `StepSolidImporter` -> `read_step` -> `kernel.merge_representation`, exactly one solid required (`MultipleSolids` otherwise), `scale_sync` only if the scale is not 1, `export_shape` -> `capture_imported_brep` -> `WorkingSolid::ImportedSolid { brep_pack }`; the stock replaces the document with zero steps. OBJ/STL differ only in the codec (mesh sewn into a solid). The "first MANIFOLD_SOLID_BREP only" and "steps dropped" candidates do not apply (zero steps by design; the reader builds all solids and the importer refuses more than one).
Measurement: the scenario reads the displayed volume of the imported stock (`processed_volume(scene, Some(0))` -> `restore_imported_brep` -> volume).

## What is therefore established
- The exported solid is the processed solid for every format, so the loss is in the STEP codec pair (writer/reader of the cut topology) or in the restore/preview of a STEP-read solid, not in the replay.
- No defect found by reading `✍️writer`, `🏗️solid-builder`, `📖️entity-parsing` (float parsing handles `E-1`, bounds/orientation/shared edges consistent, inner bounds handled).
- Observation: a volume of exactly 1 is also what the workpiece unit-box fallback shows when the preview replay of the imported stock fails (`solid_for_spec` returns `InvalidInput("imported Process3d solid cannot be restored")`, see the unit-box fallback note in `💡️inferences/🦀️.rs`). So the leading hypothesis is: the STEP-read cut solid is accepted at import but fails `body_from_snapshot`/`import_shape` on restore, and the UI then shows the fallback box. This is a hypothesis, not a finding.

## Tests added (uncompiled, unrun)
1. `exported_cut_stock_reimports_cut_in_every_format` in `✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🧪️tests/🧱️mesh-import/🦀️.rs`: box stock, one saw cut, export OBJ/STL/STEP, re-import each through `import_process3d_model`, `processed_volume(.., Some(0))` must equal the cut volume. Expected to fail for STEP only; the assertion message names the format and both volumes.
2. `cut_solid_round_trips_with_its_cut` in the stdio STEP geometry unit tests (`🗄️stdio/🗿️artifacts/📐️step/.../🚪️io/📐️geometry/🧪️tests/🔬️unit/🦀️.rs`): kernel-level write/read of a cut box.

## Supporting fixes made in this pass (also uncompiled)
- stdio STEP geometry crate was over the 262,144-byte source boundary for its test target (263,491 bytes, caused by two include_str fixtures): the four fixture tests moved unchanged to the integration target `step_geometry_real_exports` (`🧪️tests/🌲️real-exports/🦀️.rs`, declared in `📦️packages/🦀️rust/Cargo.toml`). `repo limits --lang=en` reports 0 over (241,517 bytes).
- unit-cache stall watchdog (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧯️stall/🟦️.ts`): the compiler `tokio` was killed with exit 124 after 300 s at 0 CPU on a host that was under memory pressure (pressure warn, swap in use) because the watchdog only saw overload through a live warden state. Added `osMemoryLevelV1` (macOS `kern.memorystatus_vm_pressure_level`, Linux `/proc/pressure/memory`) as the fallback in `readHostSampleV1`; test appended to `🧪️tests/🧯️stall/🟦️.ts`. The existing watchdog already does not kill while CPU grows, while the warden has stopped the tree, while the broker queues it, and extends the window four times when overloaded; the hard ceiling for 0 % CPU on a calm host is unchanged.
- Not done: the process3d editor crate is predicted at 114 % of the compile budget (`repo limits`); its largest part is the 592-line command-surface unit test that uses `super::*` of private items, so a split is a cross-cutting refactor, left as a follow-up.

## Verify after reboot (one cargo at a time, each through `repo`)
1. `repo limits --lang=en` on the stdio STEP geometry `🦀️.rs` and its `Cargo.toml` (expect 0 over).
2. `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-stdio-step-geometry` (unit `cut_solid_round_trips_with_its_cut` plus the moved `step_geometry_real_exports`).
3. `repo test-file -- "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🧪️tests/🧱️mesh-import/🦀️.rs"` (the three-format round trip; the STEP assertion shows the reloaded volume).
4. `repo test-file -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🧯️stall/🟦️.ts"`.
Decision table for step 2/3: if the stdio test fails, the defect is in `write_step`/`read_step` of the cut topology (inspect the exported text and the faces of the cut solid: flipped faces, plane frames, loop orientation). If it passes and the process3d STEP case fails, restore/preview of the STEP-read solid is the culprit (`restore_imported_brep`, `body_from_snapshot`, `import_shape`; print the `BrepError` that `solid_for_spec` swallows into the fallback). If both pass, the scenario exported a stale component build: rebuild the component and rerun `edited-roundtrip`.

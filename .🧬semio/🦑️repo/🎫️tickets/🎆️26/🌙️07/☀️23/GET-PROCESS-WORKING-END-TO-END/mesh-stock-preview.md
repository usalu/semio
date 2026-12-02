# Mesh-stock preview (scenario-machines defect 1)

Status: NOT verified by a run. The native law could not be executed because the volume is full (ENOSPC).

## Findings
- The failing law and the reason surface already exist in the tree (committed in a3fa1c8d2c77), so nothing was written twice:
  - Law: `process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/🧪️tests/🔬️unit/🦀️.rs:385-427` (`obj_imported_stock_previews_cuts_and_failed_previews_name_their_reason`). It imports a 12-triangle OBJ box through `import_process3d_model`, expects `processed_volume` of the whole box, a slot, a notch and a bore to succeed with the exact volumes, and expects the "Preview failed: <reason>" (en) / "Vorschau fehlgeschlagen: <reason>" (de) engagement status for a broken step. Test target: `semio-s-artifact-process-process3d-editor --test process3d_workpiece_window`.
  - Reason surfaced: `.../🪚️workpiece/🦀️.rs` `Process3dPreviewCache.failure` (line ~124), set in `build_preview_cache` (~169-184, `Err(error) => ... Some(error.to_string())`), rendered localized in `engagement` (~236-237).
  - The law covers OBJ only; no STL variant exists yet (STL import uses the same `import_stl_to_body` mesh path, so the same fix applies).
- Root cause: not independently confirmed (no run). The importer (`🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🩺️healing-exchange-and-tessellation/🦀️.rs:64-71`, `import_obj_sync`/`import_stl_sync`) does not merge coplanar triangles; the law is the discriminator for that suspicion. The file is under heavy concurrent edit by others.
- Browser evidence (`🗑️generated/k2300-machines-import-report.json`): `I-obj-8c` shows the Generic Saw cut on the OBJ stock working (0.006 -> 0.005 m3, 1/1 steps), so the defect did not reproduce in that hub build. `I-stl-2` imports fine, no STL cut step in that scenario.
- Non-console failing steps there: `I-obj-8b` and `I-obj-8b2` only carry the console error `interaction selection lost reason=store-readback-lost` / `persist-skipped` (selection persistence). They are NOT this defect: the cut still commits (`I-obj-8c`).

## Test results
- `./mesh-stock-cargo.sh obj_imported` (via `repo capacity run --memory=7168`): waited in the queue ~10 min, then the gate crashed in `takeLock` (`host-capacity/🎫️gate/🟦️.ts:289`) because the disk is full (`/System/Volumes/Data` 442 MB free of 228 GB; `native-tests` alone is 42 GB). No law result. Output: `🗑️generated/mesh-stock-cargo.txt`.
- Rerun after space is freed: `./mesh-stock-cargo.sh obj_imported` then `./mesh-stock-cargo.sh` (whole window suite).

## Update (STL law added, second attempt)
- Law extended: the unit test now has shared helpers (`base64_data_url`, `unit_box_obj`, `unit_box_stl`) and two tests, `obj_imported_stock_...` and `stl_imported_stock_previews_cuts_and_failed_previews_name_their_reason`, both calling `mesh_imported_stock_previews_cuts_and_failed_previews_name_their_reason` (same file as above). Filter: `imported_stock`.
- Runs through `repo capacity run` (script `mesh-stock-cargo.sh`, now `-j 1`):
  - 7168 MB, `obj_imported`: exit 1, gate crashed on ENOSPC (disk full).
  - 7168 MB, `imported_stock`: queued ~97 min, then exit 1 (queue wait cancelled with SIGTERM by the coordinator, who killed the 7 GB head).
  - 4500 MB, `-j 1`: admitted, dependencies compiled (545 crates), then the test crate's rustc was SIGTERMed (memory guard, the link/compile peaks near 7 GB): exit 101, `mesh-stock-cargo-4500-sigterm.txt`.
  - 6000 MB, `-j 1`: queued ~7100 s, admitted, dependencies compiled, then the test crate's rustc was again SIGTERMed (exit 101, `🗑️generated/mesh-stock-cargo.txt`, no compile error, 9 warnings only). `repo capacity status` shows the memory guard cancelled a unit `process3d_workpiece_window|host` that peaked at 5549 MB "above its final link ceiling of 4096 MB, not on the carving list: carve it along the domain taxonomy". So the workpiece-window test target cannot link under the current guard policy; this blocks running the law, independent of the defect.

Result: law NOT run, no exit 0. Needed next: either carve/declare a link budget for `process3d_workpiece_window` (>= 5600 MB) or run the law in a smaller test target that still includes the workpiece unit file.

## Final result
- Status: the defect does not reproduce on the current tree; root cause unconfirmed. The law was never observed red (the tree already had the law and the failure notice when this work started), so no root-cause claim or fix is made. Earlier lines of this file that call the triangle-merge suspicion a cause are hypotheses only.
- Link budget: the earlier raised carving entry for `process3d_workpiece_window|host` (budget 6104, action `split-tests`) was removed again from `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json`, and the target was split instead:
  - New test target `process3d_workpiece_mesh_import` (`…/🪚️workpiece/🧪️tests/🧱️mesh-import/🦀️.rs`, registered in `…/✏️editor/📦️packages/🦀️rust/Cargo.toml`) holds the OBJ and STL laws plus their helpers; the original `process3d_workpiece_window` keeps the other tests.
  - `process3d_workpiece_mesh_import` at `--memory=4096 -j 1`: exit 0, `obj_imported_stock_... ok`, `stl_imported_stock_... ok`, `2 passed; 0 failed` (`🗑️generated/mesh-stock-process3d_workpiece_mesh_import.txt`).
  - `process3d_workpiece_window` (remaining 9 tests) at `--memory=4096 -j 1`: linked and ran under the 4096 MB ceiling without a guard cancellation (so no carving entry is needed), but exit 101 with `6 passed; 3 failed`: `render_world_scene_contains_processed_mesh` and `renderer_camera_gesture_republishes_the_pose_without_resetting_the_field_of_view` panic `live original Store slot remains allocated` (framework store `🌱️genesis/📦️store/🦀️.rs:19`), and `workpiece_hover_is_local_and_click_commits_at_the_preview_center` fails with `interactive-job.unknown-key`. None touch mesh import; these tests were not changed by this work, and they were never run before the split, so whether they were red before is unknown (concurrent framework edits are a likely cause). Output: `🗑️generated/mesh-stock-process3d_workpiece_window.txt`.
  - Unit-ceiling contract test (`bun test ./…/🧢️unit-ceiling/🟦️.ts`): 13 pass, 0 fail, after the entry's removal.

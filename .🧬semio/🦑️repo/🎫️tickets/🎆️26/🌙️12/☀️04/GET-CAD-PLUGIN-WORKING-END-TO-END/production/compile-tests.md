# 🧪️ Compile and test run (2026-12-24)

Compile driver report. All commands run through `nc.sh` (toolchain nightly-2026-07-20, `CARGO_INCREMENTAL=0`, no debuginfo) under a capacity grant.

## Compile (run)

| Step | Result |
|---|---|
| CAD workspace `check --workspace --lib` | exit 0 |
| CAD workspace `check --workspace --tests` (06:39, after the test split) | exit 0 |
| 4 extensions `check --workspace --lib` | exit 0 (building and building-structure re-run at 06:45) |
| Hub `semio-hub-cad`, `-component`, `-viewer-app`, `-editor-app` `check` | exit 0 (first run; re-run below) |

## Tests (one line per test binary)

| Binary | Passed | Failed | Note |
|---|---|---|---|
| cad_editor_commands_engagement `backbone_commits` (08:08, before the redo fix) | 2 | 3 | redo after two undos loses the cone (fix by af25, not yet re-run); offline cone creates nothing (open); composed-parent law used the wrong window (test fixed) |
| cad-interaction lib | 117 | 8 | see failures |
| cad-interaction-spec lib | 10 | 1 | see failures |
| cad-io lib | 38 | 2 | see failures |
| cad-model lib | 14 | 1 | see failures |
| cad_model_laws | 21 | 1 | see failures |
| cad-mutations lib (incl. layers) | 116 | 0 | |
| cad_mutation_laws | 68 | 1 | see failures |
| cad-interaction-scene, -commits | 0 | 0 | no tests in these crates |

## Fixed while compiling

- Missing `styling` in three `CadObject` literals (`🧱️results`, `🏗️construct`); `refresh_picks` takes `Arc<CommitScene>`; snap-kind list type; `SetSnap.kind`/`SetGridStep.step` public; panels depend on `cad-interaction`.
- Workspace dependency rows: `semio-s-plugin-block-exchange` (block 2d/3d/5d workspaces, hub).
- `semio_os_spr` re-exports `payload_reference`; `FolderEndpoint::write_archive` returns the stored bytes.
- `decode_cad_import_objects` handles IFC.
- Stale test code: `serialization::decode_document_pack_bytes`, OBJ `.remove(0)` placement, `CadPlayView.shapes`, `node_name` import, `Arc<CommitScene>` default, JSON position value.
- Operation progress body: rows as a `Vec` (the two branches had different array types).

## Memory

- `test --workspace` was cancelled twice by the memory warden (cargo tree 10.0 GB at `-j 2`, 10.4 GB at `-j 1`). Prime suspect, by reading: `cad_model_laws` instantiated the whole editor in the schema crate. Its four runtime modules, the app roster and the declaration law moved to the new test binary `cad_mounted_runtime` in the facade crate; the schema crate no longer depends on editor, viewer or facade. Not yet measured.

## Final numbers (09:17, run, with the fixes below)

| Binary | Passed | Failed |
|---|---|---|
| cad-interaction lib | 118 | 7 |
| cad-interaction-spec lib | 11 | 0 |
| cad-io lib | 39 | 1 |
| cad-model lib | 15 | 0 |
| cad_model_laws | 21 | 1 |
| cad-mutations lib | 116 | 0 |
| cad_mutation_laws | 68 | 1 |
| **Light total** | **388** | **10** |
| `backbone_commits` as a group (09:03) | 5 | 1 |
| `a_commit_made_offline…` alone with `--nocapture` (09:06) | 1 | 0 |

Offline cone case, cause unknown: it failed twice inside the group ("solid.cone created no object") and passed when run alone, so it looks dependent on the other tests running in parallel (not proven); no publication or refusal line was printed in the passing run.

The 08:35 table and list above are superseded.

## Fixes of this round (run unless noted)

- Demo `.cad` asset has `layers=[ ]`; one law parses both shipped examples.
- `interpolatedPoints` refuses a repeated point; the value name `text` exists; STEP import ignores the translator's product name.
- Test defect: the modelling-tools harness now applies `start` as the editor does.
- Wire extrude z was a stale expectation (topology is now local to the object's low corner), not a product defect. The test was rewritten after the last run: **not run**.

## Remaining failures, one line each

- `commits::a_sloped_part_persists_as_an_exact_prism_up_and_down`: centre off by the origin; caused by my earlier test-helper change, reverted after the run (**not run**).
- `commits::every_interaction_commits_the_result_its_fixture_declares`: fixture does not list every catalog interaction.
- `every_prompt_states_its_goal_briefly_in_both_languages`: `curve.offset` prompt is a key list.
- `every_kind_is_built_in_the_frame_of_the_construction_plane`: sphere bound 15.973, oracle 16.
- `every_modelling_tool_builds_what_its_fixture_declares`: revolved cylinder area 12.313 vs 12.566, cone 12.904 vs 13.329 (looks like the profile flattening; product, unconfirmed).
- `move_interaction_commits_the_selection_delta`: `inject_selection` refused.
- `every_typed_value_of_the_catalog_has_a_name_in_both_languages`: `solid.tube: set.inner` has no name (product).
- `curves_are_counted_as_omitted_by_mesh_formats_and_kept_by_step`: count 0.
- `sqlite_snapshot_cad_parent_complete_and_empty_owned_domains…`: 11 tables, law says 7 (stale).
- `installed_parent_operation_wire_uses_the_authored_binary_codec`: "installed parent wire did not retire".

## Open (not run)

- `cad_mounted_runtime`, the other CAD editor suites, BREP blend, offset and engine, io export checks, `component-picks`, payload validator tests, wgpu shell crates, TypeScript tests.
- Disk fell to 15 GiB; test executables were deleted from the scratch build folder.

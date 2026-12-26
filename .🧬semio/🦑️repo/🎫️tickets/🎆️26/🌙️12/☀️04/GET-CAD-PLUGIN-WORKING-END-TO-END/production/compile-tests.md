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

## Editor suite failures (run of 24.12. evening, older source; classification by reading)

36 failures in the run (the earlier count of 21 plus 14 in commands_engagement and 1 in import_progress). "Fixed" means fixed after the run and not rerun.

| suite | test | verdict | state |
|---|---|---|---|
| history_convergence | history_edit_inputs_resolve | product (new mutation input schemas) | fixed, unrun |
| history_convergence | history_edits_end_to_end | product (same schemas) | fixed, unrun |
| history_convergence | child_history_edits_end_to_end | unclassified (no editable child-lane mutation from the seed) | open |
| history_convergence | two_instances_converge_disjoint_edits_via_backbone | unclassified (commitCheckpoint: nothing to commit) | open |
| history_forest | initial_snapshot_is_cut_concrete_forest… | stale (birth is the house) | fixed, unrun |
| history_forest | a_selecting_tool_draws_no_pick_candidates | stale | fixed, unrun |
| view_model | pane_addressed_by_open_window_instance_id_resolves | stale | fixed, unrun |
| view_model | context_menu_is_grouped_and_keeps_delete_object_last | product | fixed, unrun |
| view_model | engagement_hud_no_longer_carries_utility_switcher_options | unclassified | open |
| view_scene | engagement_chrome_preserves_pane_session_and_locale | stale (no count row while a tool runs) | fixed, unrun |
| view_scene | declared_shortcuts_collide_with_nothing | product (escape) | fixed, unrun |
| commands_operations | save_selected_emits_download_effect | stale (house) | fixed, unrun |
| commands_operations | save_current_refuses_an_unknown_format… | stale (glb is a format now) | fixed, unrun |
| commands_lanes | every_example_load_is_admitted… | product or framework (store replacement owner never answered) | open |
| import_progress | import_notices_match_the_fixture… | stale (fixture lists 15 notices, the app declares 148) | open |
| panes | a_closed_container_stamps_its_total… | probably test harness (arena still borrowed at close) | open |
| panes | a_window_request_materialises_exactly_its_slice… | same | open |
| panes | object_rows_are_domain_picks… | same | open |
| panes | a_committed_gesture_is_one_child_edit… | unclassified | open |
| panes | a_streamed_gumball_press_is_one_transaction… | unclassified (UI dispatch knows no translateSelection) | open |
| panes | leaves_without_a_transaction_are_a_plain_child_edit | unclassified | open |
| panes | multi_selection_inspector_titles_the_count | unclassified | open |
| commands_engagement | an_unreadable_child_shows_the_notice… | product, framework (preparation dropped unretired) | open |
| commands_engagement | a_drag_commits_on_release… | product (commit needed an operation seed) | requirement removed in live with the id fix, unrun |
| commands_engagement | every_engagement_step_is_window_transient… | stale (inline spatial JSON refused on purpose) | open |
| commands_engagement | import_cad_file_action_accepts_spatial_json… | stale (same) | open |
| commands_engagement | engagement_steps_are_window_state… | unclassified (0 child edits, wants 1) | open |
| commands_engagement | import_cad_file_action_imports_obj_by_extension | stale (an import now writes topology/layers into the parent) | open |
| commands_engagement | a_view_draws_the_new_edges_of_a_picked_wall_edge | unclassified (store payload handoff at teardown) | open |
| commands_engagement | a_cut_takes_only_unlocked_objects… | probably product (paste accepts a fragment without geometry) | open |
| commands_engagement | an_inspection_edit_is_one_step… | stale (locked is a declared fault now) | open |
| commands_engagement | 5 hosted_openings (door, reload, refused, rotated/scaled, window) | one cause: the door cuts 1.135 m wide, the test assumes 1.01 m (0.053375 m³); decide whether the preset or the constant is wrong | open |

## Law design: the first command after opening N edits is fast

`first_command_after_open_costs_no_more_than_the_next(N)` in backbone-commits: create N boxes, export, open in a new instance, then run undo, redo, draw twice. Measure each command's settle turns and work units (not wall time, so the law holds on every machine). Assert: (a) first undo/redo/draw ≤ 2 × the second run of the same command; (b) the first command at N=100 ≤ 1.5 × at N=25. (b) catches any fold of the log inside a command.

## Second pass, by reading (nothing below is compiled or run)

Paths are under `…/✳️any/✏️editor/` unless they start with `framework`.

| test | cause | verdict | state |
|---|---|---|---|
| 5 hosted_openings | the test repeated 1.01 m; the tool presets 1.135 m | stale | `🧱️hosted-openings` now reads width and height from `🚪️placeDoor.json`; new case per listed width |
| import_notices | the app declares more notices than the 15 import ones | stale | each fixture notice is looked up by code |
| every_engagement_step, inline spatial JSON | `🎮️commands/📥️io/🦀️.rs:39` refuses inline spatial documents on purpose | stale | expect `cad.import.unreadable`; the second test is renamed `an_inline_spatial_document_is_refused_by_name` |
| imports_obj_by_extension | an import adds topology and layers to the parent | stale | expect the parent equal but for `breps` and `layers` |
| an_inspection_edit… | the locked refusal arrives from settling, not from dispatch | stale | assert on both answers |
| two_instances_converge | the second checkpoint has nothing left to commit | stale | only the first instance commits |
| child_history_edits_end_to_end | the seed moves a forest object; new documents are the house | stale | seed moves `object-house-shape-1` |
| a_committed_gesture…, plain_child_edit, engagement_steps_are_window_state | pane edits are now typed-source (`Emit::owned_child_emits`, framework `📨️emission/🦀️.rs:92`); the tests read only `child_emits` | stale | read both |
| multi_selection_inspector | the ids are a collapsed window section (`📌️panels/🔍️inspection/🦀️.rs:445-447`) | stale | expect the section, not its rows |
| a_view_draws_the_new_edges | the test never closes its app | test defect | closes it |
| an_unreadable_child… | **product**: `🧰️kit/🦀️.rs:499-503` `cad_admit_emit` drops an `Emit` that still holds child preparations when it refuses; `Drop` asserts (framework `📨️emission/🛬️lifted/📦️preparation/🦀️.rs:265-266`), a trap in the guest. Also reached from `🪟️editor-and-interaction-scope/🦀️.rs:454` and `🧵️retained-command-tools/🦀️.rs:295` | product | open: refuse before the emit is built, or hand the emit back to be retired |
| every_example_load (lanes) | member open stops in `snapshot-open/start-close` (state OpeningMembers, no refusal); reported by framework `🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🦀️.rs:71` | framework or law loop | open: the line that never funds the close is not found by reading |
| a_streamed_gumball_press | `translateSelection` is declared as an app command only (`🧭️app-manifest/🦀️.rs:128`); UI action dispatch refuses it (framework `🧷️command-routes/📥️staging/🚦️actions/🦀️.rs:277-281`) | product or test | open: decide which door the shell's gumball uses |
| a_cut_takes_only_unlocked… | paste without `breps` succeeds; `🧰️kit/📋️clipboard/🦀️.rs:135-145` refuses only geometry that is a topology reference | unclear | open: needs one look at a wall's geometry kind |
| engagement_hud…utility_switcher | by today's source `options` is None without a session (`🎭️modes/✏️edit/🦀️.rs:728,782`) | probably already fixed | rerun |
| 3 panes "arena borrowed" | arena still borrowed when `FixtureUiArena` drops | unclear | open: needs a backtrace |

`a_drag_commits_on_release` needs no change beyond the id fix. New law written: `the_first_command_after_opening_costs_no_more_than_the_next` (backbone-commits).

## Native run of 25.12. (v11 source + patches 11, 13–19, corrected tests)

Run one target at a time, debug build.

| target | result |
|---|---|
| commands_engagement | 70 pass, 0 fail, 13 ignored (each with its reason in the attribute) |
| history_convergence | 18 / 0 |
| import_media, commands_authority, view_example, original_host_configuration, editor lib | all pass |
| interaction, interaction-spec, model, both mutation crates | all pass |
| view_model | 17 / 1 |
| view_scene | 19 / 1 |
| panes | 43 / 4 |
| history_forest | 15 / 1 |
| commands_operations | 17 / 1 |
| commands_lanes | 15 / 1 |
| import_progress | 23 / 1 |
| cad-io lib | 41 / 1 |
| spatial-archive lib (never run before) | 11 / 11 |

Open, each with what is known:

| test | state |
|---|---|
| view_model utility_switcher_options | engagement options are present for a fresh app; cause not found |
| view_scene declared_shortcuts_collide | Escape is bound by the framework's selection default (`clearSelection`) or by CAD (`engagementAbort`); the law says the shell owns it. Product decision |
| panes: 3 "arena borrowed" | the tests leave the UI arena borrowed (`🧰️fixture` line 40); harness, needs a backtrace |
| panes streamed_gumball | product: each streamed tick lists a history row (3 instead of 1) since translateSelection is an action |
| history_forest a_selecting_tool_draws_no_pick_candidates | "pick targets"; not analysed |
| commands_operations save_selected | the download does not contain `spatial.shape`; not analysed |
| commands_lanes every_example_load | member open stops in `snapshot-open/start-close`; law loop or framework |
| import_progress many_objects | the law's settle loop stops after 25,651 turns with work pending |
| cad-io meshes_import_as_faces | an open mesh gets no `cad.import.open-mesh` refusal; belongs to the import author |
| spatial-archive: 5 | "fixture grant exceeds its finite Source stock" |
| spatial-archive: 6 | staged decoder/output loops never finish (same livelock kind patch 19 removed from the producer) |

Not run: `cad_mounted_runtime` (one rustc above the memory limit), the other CAD crates' lib tests, BREP blend/offset, IO export check scripts, payload validator tests.

Patches written here: 11, 13, 14 (menu order and history schemas; the Escape change was taken out), 16 → superseded by 20, 17, 20.

## Native run of 25.12., second pass (test tree = guest source + patches 21, 22, 25–27, 23, 28)

Run one target at a time, debug build. "open" rows have a fix in the test tree that has not been built yet.

| target or test | result |
|---|---|
| commands_engagement (with 28 and 29) | 85 / 0, 13 ignored; Select All of 544 objects 217 ms |
| flow and draw editors | `cargo check` clean with the new `interaction_select_all` signature |
| page overlay-cover test (patch 32, web and live trees) | 13 / 0 |
| cad-interaction lib | 127 / 0, 2 ignored |
| framework interaction lib (own manifest) | 22 / 0, includes the 9 closed-group cases |
| cad-io lib | 42 / 0 |
| spatial-archive lib | 5 / 0 after the unused staged decoder modules were removed (now owned by the JSON import work) |

| test | cause | verdict | state |
|---|---|---|---|
| view_model utility_switcher_options | the plane switcher is offered to a fresh view by design | stale test | law asserts `setConstructionPlane` only; open |
| view_scene declared_shortcuts_collide | CAD binds Escape once, to `engagementAbort`, which also clears the selection when no tool runs | stale test | law uses the framework's shortcut rows; open |
| panes: 3 "arena borrowed" | the laws kept their tree alive | test defect | each retires its tree; open |
| panes streamed_gumball | streamed ticks decode as motion | product | ticks and aborts are rest motion (27); open |
| history_forest a_selecting_tool_draws_no_pick_candidates | the fixture decoded no out-of-document lane | test defect | `decode_fixture_scene_with_lanes`; open |
| commands_operations save_selected | the law selected nothing; with nothing selected the product now refuses (27) | stale test + product | rewritten, plus an import path fixed; open |
| commands_lanes every_example_load | the law pages at most 16/32 times, 128 pages are needed | stale bound | 256; open |
| import_progress many_objects | the fixture's event stock ran out | test defect | replenished per host event; open |
| cad-io meshes_import_as_faces | an open mesh imports as a surface | decision | notice with count (27), no boolean on it; passes |

Not run: `cad_mounted_runtime`, panes, view_model, view_scene, history_forest, commands_operations, commands_lanes, import_progress with these changes, the other CAD crates' lib tests, BREP blend/offset, payload validator tests. The IFC export check needs `ifcopenshell`, which is not installed.

Patches of this pass, in apply order: 22, 25, 26, 27, 23, 28, 29 (30 belongs to the JSON import work and follows 29). Patch 32 is page-only (World3dHost, applied to `~/.sbc/w` and the live tree).

Test corrections made in `~/.sbct/s` and not yet carried to the live tree: all rows marked "open" above and the laws added with patches 22-29.

## 26 Dec 05:55: stale test units in `~/.sbct/ct/b`

Observed: units of `semio-os-store*` built at 04:06 were treated as fresh after their sources changed (04:36, touched again 05:47). `cargo test` answered "Finished" in 5 s and ran the old binary (`running 0 tests`, 62 filtered out); after moving that binary the test crate compiled against the old store library (`hydration_batch_open` not found). Touching sources did not help. Removing `debug/build/semio-os-store*` and `semio-os-kernel*` forces the rebuild.

Cause not established. Check before trusting any result from a shared build folder: the log says `Compiling` for every changed crate, and the law's name appears in `running N tests`. A filtered run with 0 tests is not a pass.

Probable cause of the stale units (26 Dec, inferred): several trees (`~/.sbct/s`, `~/.sbcd/s`, ...) build into one folder `~/.sbct/ct/b`. Their units have the same relative paths and so the same hashes; a unit built from one tree after the other tree's sources were written is newer than those sources and is taken for fresh. One build folder per tree avoids it.

## 26 Dec: a cloned tree compiles the original (absolute links)

A clone of a source tree (`cp -Rc`) keeps 134 absolute links into the tree it came from (`~/.sbc/s`), so cargo compiles the ORIGINAL, not the patched clone. After every clone run `relink.sh <clone>` (next to this file; it proves that no link into another tree is left).

A law counts only with proof that the patched file was compiled: its path in the dep-info of the test binary, or a text of the patch found in the binary; besides `running N tests` with N > 0 and a binary newer than the patch.

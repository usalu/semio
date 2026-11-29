# 🧪 Model Workspace Test Cycle 67

- started: 11-29 02:03, ended: 11-29 04:06, bless: 1
- exit: 101
- ok binaries: 509, failed binaries: 5, failed tests: 42

## Compile errors
```
133929-     Running unittests 🦀️.rs (/Users/ueli/Documents/semio/.cache/b/r/m/u/l/p7c9473/prototype/build/semio-s-artifact-bim-model-ifc/8d42fc1450bb3c5a/out/semio_s_artifact_bim_model_ifc-8d42fc1450bb3c5a)
133930-
133931-running 0 tests
133932-
133933-test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
133934-
--
136152-     Running unittests 🦀️.rs (/Users/ueli/Documents/semio/.cache/b/r/m/u/l/p7c9473/prototype/build/semio-s-artifact-bim-model-tests-5/04fd3cbf8033437e/out/semio_s_artifact_bim_model_tests_5-04fd3cbf8033437e)
136153-
136154-running 92 tests
136155-test mirror::render::envelope::tests::the_centre_is_the_mean_of_the_corners ... ok
136156-test mirror::render::envelope::tests::a_surface_without_a_u_value_is_neutral_and_no_step_of_the_scale_is ... ok
136157-test mirror::render::envelope::tests::the_mode_decides_which_fact_colours_a_surface ... ok
--
136270-     Running unittests 🦀️.rs (/Users/ueli/Documents/semio/.cache/b/r/m/u/l/p7c9473/prototype/build/semio-s-artifact-bim-model-utilities/06933e29c367c4af/out/semio_s_artifact_bim_model_utilities-06933e29c367c4af)
136271-
136272-running 0 tests
136273-
136274-test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
136275-
--
137136-     Running unittests 🦀️.rs (/Users/ueli/Documents/semio/.cache/b/r/m/u/l/p7c9473/prototype/build/semio-s-artifact-bim-model-values/893e06450d332374/out/semio_s_artifact_bim_model_values-893e06450d332374)
137137-[repository:command] still running after 7184 s
137138-
137139-running 0 tests
137140-
137141-test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
--
137315-     Running unittests 🦀️.rs (/Users/ueli/Documents/semio/.cache/b/r/m/u/l/p7c9473/prototype/build/semio-s-artifact-bim-model-wall-geometry/fb6c1159bb5f2e3b/out/semio_s_artifact_bim_model_wall_geometry-fb6c1159bb5f2e3b)
137316-
137317-running 107 tests
137318-test mirror::standards::v1::subsets::any::schema::inferences::element_solids::beams::tests::a_beam_depends_on_the_storeys_of_the_columns_it_can_join ... ok
137319-test mirror::standards::v1::subsets::any::schema::inferences::element_solids::beams::tests::the_section_is_dropped_so_its_highest_point_touches_the_reference_line ... ok
137320-test mirror::standards::v1::subsets::any::schema::inferences::element_solids::beams::tests::an_inclined_beam_climbs_linearly_and_keeps_its_section_perpendicular ... ok
--
139067:error: 5 targets failed:
139068-    `-p semio-s-artifact-bim-model-gestures-tests --lib`
139069-    `-p semio-s-artifact-bim-model-tests-4 --lib`
139070-    `-p semio-s-artifact-bim-model-tests-5 --lib`
139071-    `-p semio-s-artifact-bim-model-v1 --lib`
139072-    `-p semio-s-artifact-bim-model-viewer --test viewer`
139073-[repo cargo] units: 1260 in total, 0 local hits, 0 fetched from the fleet (0 served from the lane seed), 1260 compiled here, 0 offloaded to other machines, 0 build scripts served
```

## Infrastructure
```
3774:warning: a `-j` argument was passed to Cargo but Cargo is also configured with an external jobserver in its environment, ignoring the `-j` parameter
126436:[unit-cache] Unit semio_s_artifact_bim_model_window_plan needs more memory than this machine carries and no larger machine claimed it within 20 s (infrastructure cache endpoint unreachable): it compiles here alone under the memory wa
126438:[unit-cache] Unit semio_s_artifact_bim_model_window_plan compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
126577:[unit-cache] Unit semio_s_artifact_bim_model_window_sheet needs more memory than this machine carries and no larger machine claimed it within 20 s (infrastructure cache endpoint unreachable): it compiles here alone under the memory w
126579:[unit-cache] Unit semio_s_artifact_bim_model_window_sheet compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
126592:[unit-cache] Unit semio_s_artifact_bim_model_window_section needs more memory than this machine carries and no larger machine claimed it within 20 s (infrastructure cache endpoint unreachable): it compiles here alone under the memory
126594:[unit-cache] Unit semio_s_artifact_bim_model_window_section compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
126659:[unit-cache] Unit semio_s_artifact_bim_model_window_sheet needs more memory than this machine carries and no larger machine claimed it within 20 s (infrastructure cache endpoint unreachable): it compiles here alone under the memory w
126661:[unit-cache] Unit semio_s_artifact_bim_model_window_sheet compiles here alone: every compile slot of this machine is held for it until it is done, under the memory warden.
```

## Failures
### gestures-tests
- `bim-gesture-app` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::gestures::app_tests::a_move_shows_the_preview_in_the_window_transient_and_never_touches_the_document` at 🧷️app/🦀️.rs:25:10: :: the mounted gesture law holds: Any { .. }
- `bim-gesture-app` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::gestures::app_tests::switching_the_utility_cancels_the_gesture_of_the_window` at 🧷️app/🦀️.rs:25:10: :: the mounted gesture law holds: Any { .. }
- `bim-gesture-app` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::gestures::app_tests::escape_cancels_the_chain_and_a_double_click_ends_it` at 🧷️app/🦀️.rs:25:10: :: the mounted gesture law holds: Any { .. }
- `bim-gesture-app` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::gestures::app_tests::the_select_utility_selects_the_wall_under_the_press_and_a_hotkey_arms_a_utility` at 🧷️app/🦀️.rs:25:10: :: the mounted gesture law holds: Any { .. }
- `bim-gesture-app` at semio-plugin-testing-laws-0.1.0/../../🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs: :: registered fixture did not reach its exact terminal-empty witness after 4159 turns (63 active, 4096 consecutive idle), last close quote RetirementDemand { copy_bytes: 0, capacity_bytes: 0, release_bytes: 27, depth: 4 } against remaining grant RetainedCloneGran
- `mirror::editor::bim::gestures::app_tests::an_offset_previews_in_the_window_transient_and_its_closing_click_writes_one_undoable_row` at 🧷️app/🦀️.rs:25:10: :: the mounted gesture law holds: Any { .. }
- `bim-gesture-app` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::gestures::app_tests::the_world_window_draws_with_the_ground_point_of_its_ray` at 🧷️app/🦀️.rs:25:10: :: the mounted gesture law holds: Any { .. }
- `bim-gesture-app` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::gestures::app_tests::the_gesture_in_progress_shows_in_the_3d_window_as_its_engagement_preview` at 🧷️app/🦀️.rs:25:10: :: the mounted gesture law holds: Any { .. }
- `bim-gesture-app` at semio-plugin-testing-laws-0.1.0/../../🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs: :: registered fixture did not reach its exact terminal-empty witness after 4159 turns (63 active, 4096 consecutive idle), last close quote RetirementDemand { copy_bytes: 0, capacity_bytes: 0, release_bytes: 27, depth: 4 } against remaining grant RetainedCloneGran
- `mirror::editor::bim::gestures::app_tests::a_wall_is_drawn_with_the_arrow_keys_alone_through_the_mounted_window` at 🧷️app/🦀️.rs:25:10: :: the mounted gesture law holds: Any { .. }
- `bim-gesture-app` at semio-plugin-testing-laws-0.1.0/../../🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs: :: registered fixture did not reach its exact terminal-empty witness after 4159 turns (63 active, 4096 consecutive idle), last close quote RetirementDemand { copy_bytes: 0, capacity_bytes: 0, release_bytes: 27, depth: 4 } against remaining grant RetainedCloneGran
- `mirror::editor::bim::gestures::app_tests::two_clicks_of_the_wall_tool_write_one_wall_in_one_undoable_row_through_the_mounted_app` at 🧷️app/🦀️.rs:25:10: :: the mounted gesture law holds: Any { .. }
- `bim-gesture-app` at 🧪️tests/🧰️fixture/🦀️.rs:279:256: :: settle the typed operation: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copied_b
- `mirror::editor::bim::gestures::app_tests::a_wall_is_typed_through_the_entry_field_of_the_mounted_window_and_escape_empties_the_field` at 🧷️app/🦀️.rs:25:10: :: the mounted gesture law holds: Any { .. }
### tests-4
- `mirror::standards::v1::subsets::any::schema::inferences::view_linework::tests::a_sliver_at_the_end_of_an_outline_joins_its_neighbour_and_an_isolated_one_is_dropped` at 🖼️view-linework/🧪️tests/🔬️unit/🦀️.rs:309:5: :: assertion `left == right` failed: [Piece { element: "long", a: [0.0, 0.0], b: [1.0, 0.0], visible: true }, Piece { element: "other", a: [1.0, 0.0], b: [1.0003, 0.0], visible: true }, Piece { element: "alone", a: [2.0, 0.0], b: [2.0003, 0.0], visible: true }]
### tests-5
- `mirror::standards::v1::subsets::any::io::export::svg::projection::tests::the_subject_report_equals_the_table_the_lxml_and_shapely_oracle_measured_from_the_committed_file` at 🚪️io/📤️export/🎨️svg/📏️projection/🧪️tests/🔬️unit/🦀️.rs:104:13: :: assertion `left == right` failed: v-elevation-east.lines
### v1
- `mirror::editor::bim::completeness_tests::activating_a_finding_selects_its_elements_in_the_shared_elements_domain_without_touching_the_document` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::completeness_tests::moving_a_wall_between_storeys_by_menu_key_or_drop_is_one_undoable_row_and_its_openings_follow` at semio-plugin-testing-laws-0.1.0/../../🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs: :: registered fixture did not reach its exact terminal-empty witness after 4107 turns (11 active, 4096 consecutive idle), last close quote RetirementDemand { copy_bytes: 0, capacity_bytes: 0, release_bytes: 27, depth: 4 } against remaining grant RetainedCloneGran
- `mirror::editor::bim::completeness_tests::splitting_and_flipping_walls_are_single_undoable_rows_of_the_mounted_app` at semio-plugin-testing-laws-0.1.0/../../🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs: :: registered fixture did not reach its exact terminal-empty witness after 4107 turns (11 active, 4096 consecutive idle), last close quote RetirementDemand { copy_bytes: 0, capacity_bytes: 0, release_bytes: 27, depth: 4 } against remaining grant RetainedCloneGran
- `mirror::editor::bim::completeness_tests::the_mounted_issues_command_downloads_a_bcf_archive` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::completeness_tests::classifying_and_unclassifying_through_the_typed_commands_are_undoable_rows_of_the_mounted_app` at semio-plugin-testing-laws-0.1.0/../../🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs: :: registered fixture did not reach its exact terminal-empty witness after 4110 turns (14 active, 4096 consecutive idle), last close quote RetirementDemand { copy_bytes: 0, capacity_bytes: 0, release_bytes: 27, depth: 4 } against remaining grant RetainedCloneGran
- `mirror::editor::bim::completeness_tests::properties_classifications_the_project_and_typed_placements_are_undoable_through_the_mounted_app` at semio-plugin-testing-laws-0.1.0/../../🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs: :: registered fixture did not reach its exact terminal-empty witness after 4112 turns (16 active, 4096 consecutive idle), last close quote RetirementDemand { copy_bytes: 0, capacity_bytes: 0, release_bytes: 27, depth: 4 } against remaining grant RetainedCloneGran
- `mirror::editor::bim::unit_tests::a_default_name_comes_from_the_addressed_locale_and_an_unknown_kind_is_refused` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::completeness_tests::the_diagnostics_panel_of_the_mounted_app_names_a_clean_model_in_both_languages` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::completeness_tests::the_mounted_editor_creates_a_sheet_and_exports_svg_and_pdf` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::unit_tests::creating_a_storey_stacks_it_on_the_last_one_and_undo_redo_round_trips` at semio-plugin-testing-instance-laws-0.1.0/../../👯️paired-apps-history-and-convergence-laws/🦀️.rs:91:133: :: history verb redo reserved-job commit: OriginalTurnFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, 
- `mirror::editor::bim::unit_tests::deleting_walls_is_one_history_row_and_undo_restores_them` at semio-plugin-testing-laws-0.1.0/../../🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs: :: registered fixture did not reach its exact terminal-empty witness after 4107 turns (11 active, 4096 consecutive idle), last close quote RetirementDemand { copy_bytes: 0, capacity_bytes: 0, release_bytes: 27, depth: 4 } against remaining grant RetainedCloneGran
- `mirror::editor::bim::unit_tests::an_unknown_body_is_named_not_crashed_on` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::completeness_tests::the_drawing_surfaces_say_how_to_drive_them_without_a_pointer` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::unit_tests::renaming_deleting_and_undoing_walks_the_history` at semio-plugin-testing-laws-0.1.0/../../🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs: :: registered fixture did not reach its exact terminal-empty witness after 4108 turns (12 active, 4096 consecutive idle), last close quote RetirementDemand { copy_bytes: 0, capacity_bytes: 0, release_bytes: 27, depth: 4 } against remaining grant RetainedCloneGran
- `mirror::editor::bim::unit_tests::resizing_a_storey_through_set_field_re_infers_the_walls_above_it` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::unit_tests::the_library_lists_the_types_and_materials_of_the_model` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::completeness_tests::first_export::the_mounted_editor_analyzes_and_downloads_both_ifc_dialects` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::unit_tests::the_outliner_nests_the_model_and_speaks_both_languages` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::unit_tests::the_properties_panel_summarises_the_model_when_nothing_is_selected` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::unit_tests::the_world_window_renders_one_instance_per_wall_with_the_elements_domain` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::unit_tests::the_schedule_lists_the_walls_and_the_section_cuts_them` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::completeness_tests::every_window_and_panel_body_has_an_accessible_name_in_the_viewers_language` at 🧪️tests/🧰️fixture/🦀️.rs:243:164: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `mirror::editor::bim::unit_tests::closes_mid_reserved_commit` at semio-plugin-testing-acceptance-0.1.0/../../🎛️acceptance-policy-pump-and-drive/🦀️.rs:114:9: :: original acceptance app terminal close failed: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied
- `mirror::editor::bim::unit_tests::conflict_history_edits_end_to_end` at semio-plugin-testing-acceptance-0.1.0/../../🎛️acceptance-policy-pump-and-drive/🦀️.rs:114:9: :: original acceptance app terminal close failed: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied
- `mirror::editor::bim::unit_tests::history_edits_end_to_end` at semio-plugin-testing-acceptance-0.1.0/../../🎛️acceptance-policy-pump-and-drive/🦀️.rs:114:9: :: original acceptance app terminal close failed: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied
- `bim-plan-window-isolation` at 🧪️tests/🧰️fixture/🦀️.rs:279:256: :: settle the typed operation: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copied_b
- `mirror::editor::bim::unit_tests::two_plan_windows_keep_their_own_storey_and_camera_and_the_document_stays_untouched` at 🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs:422:10: :: window isolation law: Any { .. }
- `mirror::editor::bim::unit_tests::history_edit_inputs_resolve` at semio-plugin-testing-acceptance-0.1.0/../../🎛️acceptance-policy-pump-and-drive/🦀️.rs:114:9: :: original acceptance app terminal close failed: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied
### viewer --test viewer`
- `a_viewer_never_emits_a_document_mutation` at semio-plugin-testing-laws-0.1.0/../../🧪️artifact-app-laws/🔭️bounded-viewer-fixture-and-viewer-laws/🦀️.rs:327:63: :: registered fixture original close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, c
- `a_window_addressed_viewer_closes_to_its_terminal_empty_witness` at 🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs:337:135: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi
- `bim-viewer-window-isolation` at 🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs:314:140: :: original caller paid app close: PluginLifecycleFailure { effects: RetainedCloneProgress { copied_items: 0, copied_bytes: 0, retained_capacity_bytes: 0, released_bytes: 0 }, primary: Fault(Fault { retained_progress: RetainedCloneProgress { copied_items: 0, copi

# 🧪 Model Workspace Test Run 52

- exit: 101
- ok binaries: 494
- failed binaries: 19

## Failed tests
```
test mirror::editor::bim::panels::properties::data::tests::a_missing_required_property_is_a_finding_row_and_a_template_with_defaults_can_be_applied ... FAILED
---- mirror::editor::bim::panels::properties::data::tests::a_missing_required_property_is_a_finding_row_and_a_template_with_defaults_can_be_applied stdout ----
thread 'mirror::editor::bim::panels::properties::data::tests::a_missing_required_property_is_a_finding_row_and_a_template_with_defaults_can_be_applied' (19056371) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././../../../📌️panels/🔍️properties/🏷️data/🧪️tests/🔬️unit/🦀️.rs:49:5:
test result: FAILED. 10 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.75s
error: test failed, to rerun pass `-p semio-s-artifact-bim-model-bim --lib`
test mirror::standards::v1::subsets::any::io::export::ifc::ceilings::tests::a_hole_makes_the_profile_one_with_voids_and_the_net_area_drops_it ... FAILED
test mirror::standards::v1::subsets::any::io::export::ifc::ceilings::tests::a_level_ceiling_is_a_ceiling_covering_extruded_by_the_sum_of_its_layers ... FAILED
test mirror::standards::v1::subsets::any::io::export::ifc::frame::tests::a_plain_beam_stays_a_swept_extrusion_without_a_record ... FAILED
test mirror::standards::v1::subsets::any::io::export::ifc::frame::tests::beams_extrude_along_their_axis_with_the_profile_top_on_the_storey_top ... FAILED
test mirror::standards::v1::subsets::any::io::export::ifc::frame::tests::the_frame_subject_report_equals_the_table_the_ifcopenshell_oracle_measured_from_the_committed_file ... FAILED
test mirror::standards::v1::subsets::any::io::export::ifc::ifc4::tests::the_project_declares_the_library_which_declares_the_templates_and_is_associated_with_every_system ... FAILED
test mirror::standards::v1::subsets::any::io::export::ifc::projection::tests::the_report_counts_the_coverings_and_measures_only_the_flat_ceilings_with_straight_edges ... FAILED
test mirror::standards::v1::subsets::any::io::export::ifc::ramps::tests::the_report_counts_one_ramp_with_its_flights_landings_and_railings_per_resolved_ramp ... FAILED
---- mirror::standards::v1::subsets::any::io::export::ifc::ceilings::tests::a_hole_makes_the_profile_one_with_voids_and_the_net_area_drops_it stdout ----
thread 'mirror::standards::v1::subsets::any::io::export::ifc::ceilings::tests::a_hole_makes_the_profile_one_with_voids_and_the_net_area_drops_it' (19056986) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔙️cascade-restore/📦️packages/🦀️rust/🪞️mirror/././././././././../../../../../../🚪️io/📤️export/🏗️ifc/🔲️ceilings
---- mirror::standards::v1::subsets::any::io::export::ifc::ceilings::tests::a_level_ceiling_is_a_ceiling_covering_extruded_by_the_sum_of_its_layers stdout ----
thread 'mirror::standards::v1::subsets::any::io::export::ifc::ceilings::tests::a_level_ceiling_is_a_ceiling_covering_extruded_by_the_sum_of_its_layers' (19057008) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔙️cascade-restore/📦️packages/🦀️rust/🪞️mirror/././././././././../../../../../../🚪️io/📤️export/🏗️ifc/🔲️ce
---- mirror::standards::v1::subsets::any::io::export::ifc::frame::tests::a_plain_beam_stays_a_swept_extrusion_without_a_record stdout ----
thread 'mirror::standards::v1::subsets::any::io::export::ifc::frame::tests::a_plain_beam_stays_a_swept_extrusion_without_a_record' (19057842) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔙️cascade-restore/📦️packages/🦀️rust/🪞️mirror/././././././././../../../../../../🚪️io/📤️export/🏗️ifc/🏗️frame/🧪️tests/🔬
---- mirror::standards::v1::subsets::any::io::export::ifc::frame::tests::beams_extrude_along_their_axis_with_the_profile_top_on_the_storey_top stdout ----
thread 'mirror::standards::v1::subsets::any::io::export::ifc::frame::tests::beams_extrude_along_their_axis_with_the_profile_top_on_the_storey_top' (19057858) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔙️cascade-restore/📦️packages/🦀️rust/🪞️mirror/././././././././../../../../../../🚪️io/📤️export/🏗️ifc/🏗️frame/�
---- mirror::standards::v1::subsets::any::io::export::ifc::frame::tests::the_frame_subject_report_equals_the_table_the_ifcopenshell_oracle_measured_from_the_committed_file stdout ----
thread 'mirror::standards::v1::subsets::any::io::export::ifc::frame::tests::the_frame_subject_report_equals_the_table_the_ifcopenshell_oracle_measured_from_the_committed_file' (19057923) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔙️cascade-restore/📦️packages/🦀️rust/🪞️mirror/././././././././../../../../../../🚪️io/📤️exp
---- mirror::standards::v1::subsets::any::io::export::ifc::ifc4::tests::the_project_declares_the_library_which_declares_the_templates_and_is_associated_with_every_system stdout ----
thread 'mirror::standards::v1::subsets::any::io::export::ifc::ifc4::tests::the_project_declares_the_library_which_declares_the_templates_and_is_associated_with_every_system' (19058071) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔙️cascade-restore/📦️packages/🦀️rust/🪞️mirror/././././././././../../../../../../🚪️io/📤️expor
---- mirror::standards::v1::subsets::any::io::export::ifc::projection::tests::the_report_counts_the_coverings_and_measures_only_the_flat_ceilings_with_straight_edges stdout ----
thread 'mirror::standards::v1::subsets::any::io::export::ifc::projection::tests::the_report_counts_the_coverings_and_measures_only_the_flat_ceilings_with_straight_edges' (19058193) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔙️cascade-restore/📦️packages/🦀️rust/🪞️mirror/././././././././../../../../../../🚪️io/📤️export/�
---- mirror::standards::v1::subsets::any::io::export::ifc::ramps::tests::the_report_counts_one_ramp_with_its_flights_landings_and_railings_per_resolved_ramp stdout ----
thread 'mirror::standards::v1::subsets::any::io::export::ifc::ramps::tests::the_report_counts_one_ramp_with_its_flights_landings_and_railings_per_resolved_ramp' (19058271) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔙️cascade-restore/📦️packages/🦀️rust/🪞️mirror/././././././././../../../../../../🚪️io/📤️export/🏗️ifc/
test result: FAILED. 166 passed; 8 failed; 0 ignored; 0 measured; 0 filtered out; finished in 72.78s
error: test failed, to rerun pass `-p semio-s-artifact-bim-model-cascade-restore --lib`
test mirror::editor::bim::commands::set_override::tests::a_formula_naming_an_unknown_parameter_parses_here_and_is_refused_by_the_mutation ... FAILED
---- mirror::editor::bim::commands::set_override::tests::a_formula_naming_an_unknown_parameter_parses_here_and_is_refused_by_the_mutation stdout ----
thread 'mirror::editor::bim::commands::set_override::tests::a_formula_naming_an_unknown_parameter_parses_here_and_is_refused_by_the_mutation' (19059358) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🤝️coordinate/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../../🎚️set-override/🧪️tests/🔬️unit
test result: FAILED. 57 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s
error: test failed, to rerun pass `-p semio-s-artifact-bim-model-coordinate-tests --lib`
test mirror::editor::bim::panels::coordination::component::tests::issues_are_listed_by_status_with_their_actions_and_comments ... FAILED
test mirror::editor::bim::panels::diagnostics::tests::every_category_of_a_code_has_a_label_in_both_languages ... FAILED
test mirror::editor::bim::panels::coordination::component::tests::an_issue_without_a_viewpoint_or_elements_offers_only_capture_and_comment ... FAILED
test mirror::editor::bim::panels::coordination::component::tests::a_clash_row_opens_the_four_actions_on_its_pair ... FAILED
test mirror::editor::bim::panels::outliner::views::tests::only_the_views_of_the_building_count_and_no_view_means_no_row ... FAILED
test mirror::editor::bim::panels::outliner::views::tests::the_outliner_shows_the_views_in_both_languages ... FAILED
---- mirror::editor::bim::panels::coordination::component::tests::issues_are_listed_by_status_with_their_actions_and_comments stdout ----
thread 'mirror::editor::bim::panels::coordination::component::tests::issues_are_listed_by_status_with_their_actions_and_comments' (19059390) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🤝️coordination/📦️packages/🦀️rust/🪞️mirror/././././../../../🧪️tests/🔬️unit/🦀️.rs:148:5:
---- mirror::editor::bim::panels::diagnostics::tests::every_category_of_a_code_has_a_label_in_both_languages stdout ----
thread 'mirror::editor::bim::panels::diagnostics::tests::every_category_of_a_code_has_a_label_in_both_languages' (19059407) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🤝️coordination/📦️packages/🦀️rust/🪞️mirror/././././../../../../🚨️diagnostics/🧪️tests/🔬️unit/🦀️.rs:161:13:
---- mirror::editor::bim::panels::coordination::component::tests::an_issue_without_a_viewpoint_or_elements_offers_only_capture_and_comment stdout ----
thread 'mirror::editor::bim::panels::coordination::component::tests::an_issue_without_a_viewpoint_or_elements_offers_only_capture_and_comment' (19059388) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🤝️coordination/📦️packages/🦀️rust/🪞️mirror/././././../../../🧪️tests/🔬️unit/🦀️.rs:161:51:
---- mirror::editor::bim::panels::coordination::component::tests::a_clash_row_opens_the_four_actions_on_its_pair stdout ----
thread 'mirror::editor::bim::panels::coordination::component::tests::a_clash_row_opens_the_four_actions_on_its_pair' (19059384) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🤝️coordination/📦️packages/🦀️rust/🪞️mirror/././././../../../🧪️tests/🔬️unit/🦀️.rs:84:9:
---- mirror::editor::bim::panels::outliner::views::tests::only_the_views_of_the_building_count_and_no_view_means_no_row stdout ----
thread 'mirror::editor::bim::panels::outliner::views::tests::only_the_views_of_the_building_count_and_no_view_means_no_row' (19059435) panicked at semio-ui-contract-values-0.1.0/../../🏟️collection-arena/🦀️.rs:138:63:
---- mirror::editor::bim::panels::outliner::views::tests::the_outliner_shows_the_views_in_both_languages stdout ----
thread 'mirror::editor::bim::panels::outliner::views::tests::the_outliner_shows_the_views_in_both_languages' (19059437) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🤝️coordination/📦️packages/🦀️rust/🪞️mirror/./././././../../../../🌳️outliner/🖼️views/🧪️tests/🔬️unit/🦀️.rs:94:5:
test result: FAILED. 18 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.28s
error: test failed, to rerun pass `-p semio-s-artifact-bim-model-coordination --lib`
test mirror::editor::bim::modes::edit::windows::schedule::tests::the_finish_schedule_shows_the_surface_and_the_material_name_of_every_finished_room ... FAILED
test mirror::editor::bim::panels::outliner::component::tests::a_huge_group_stays_closed_and_an_opened_one_materialises_only_the_requested_slice ... FAILED
test mirror::editor::bim::panels::outliner::component::tests::a_movable_row_offers_the_storey_move_in_its_menu_and_a_storey_row_takes_the_drop_in_both_languages ... FAILED
test mirror::editor::bim::panels::outliner::component::tests::the_labels_follow_the_locale ... FAILED
test mirror::editor::bim::panels::outliner::component::tests::the_tree_nests_site_building_storeys_and_the_element_groups ... FAILED
---- mirror::editor::bim::modes::edit::windows::schedule::tests::the_finish_schedule_shows_the_surface_and_the_material_name_of_every_finished_room stdout ----
thread 'mirror::editor::bim::modes::edit::windows::schedule::tests::the_finish_schedule_shows_the_surface_and_the_material_name_of_every_finished_room' (19059555) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📮️dispatch-context/📦️packages/🦀️rust/🪞️mirror/././././././../../../../🎭️modes/✏️edit/🪟️windows/🧮️schedule/🧪️tests/�
---- mirror::editor::bim::panels::outliner::component::tests::a_huge_group_stays_closed_and_an_opened_one_materialises_only_the_requested_slice stdout ----
thread 'mirror::editor::bim::panels::outliner::component::tests::a_huge_group_stays_closed_and_an_opened_one_materialises_only_the_requested_slice' (19060309) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📮️dispatch-context/📦️packages/🦀️rust/🪞️mirror/././././../../../../📌️panels/🌳️outliner/🧪️tests/🔬️unit/🦀️.rs:104:5:
---- mirror::editor::bim::panels::outliner::component::tests::a_movable_row_offers_the_storey_move_in_its_menu_and_a_storey_row_takes_the_drop_in_both_languages stdout ----
thread 'mirror::editor::bim::panels::outliner::component::tests::a_movable_row_offers_the_storey_move_in_its_menu_and_a_storey_row_takes_the_drop_in_both_languages' (19060310) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📮️dispatch-context/📦️packages/🦀️rust/🪞️mirror/././././../../../../📌️panels/🌳️outliner/🧪️tests/🔬️unit/🦀️
---- mirror::editor::bim::panels::outliner::component::tests::the_labels_follow_the_locale stdout ----
thread 'mirror::editor::bim::panels::outliner::component::tests::the_labels_follow_the_locale' (19060316) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📮️dispatch-context/📦️packages/🦀️rust/🪞️mirror/././././../../../../📌️panels/🌳️outliner/🧪️tests/🔬️unit/🦀️.rs:78:5:
---- mirror::editor::bim::panels::outliner::component::tests::the_tree_nests_site_building_storeys_and_the_element_groups stdout ----
thread 'mirror::editor::bim::panels::outliner::component::tests::the_tree_nests_site_building_storeys_and_the_element_groups' (19060317) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📮️dispatch-context/📦️packages/🦀️rust/🪞️mirror/././././../../../../📌️panels/🌳️outliner/🧪️tests/🔬️unit/🦀️.rs:68:9:
test result: FAILED. 66 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 25.57s
error: test failed, to rerun pass `-p semio-s-artifact-bim-model-dispatch-context --lib`
test editor::bim::entities::families::tests::a_new_family_takes_the_category_of_its_parent_and_a_new_solid_needs_its_family ... FAILED
test editor::bim::entities::families::tests::the_solid_formulas_are_written_canonical_and_text_that_does_not_parse_is_no_write ... FAILED
test editor::bim::entities::families::tests::the_family_fields_read_the_authored_values_and_write_exactly_one_sparse_leaf ... FAILED
test editor::bim::entities::families::tests::a_family_is_a_library_entry_and_its_solids_are_its_children ... FAILED
test editor::bim::entities::families::tests::what_a_family_shows_is_inferred_and_a_broken_family_counts_its_issues ... FAILED
---- editor::bim::entities::families::tests::a_new_family_takes_the_category_of_its_parent_and_a_new_solid_needs_its_family stdout ----
thread 'editor::bim::entities::families::tests::a_new_family_takes_the_category_of_its_parent_and_a_new_solid_needs_its_family' (19060499) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️entities/🧬️families/🧪️tests/🔬️unit/📦️packages/🦀️rust/././././../../🦀️.rs:12:79:
---- editor::bim::entities::families::tests::the_solid_formulas_are_written_canonical_and_text_that_does_not_parse_is_no_write stdout ----
thread 'editor::bim::entities::families::tests::the_solid_formulas_are_written_canonical_and_text_that_does_not_parse_is_no_write' (19060501) panicked at /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/std/src/sync/lazy_lock.rs:415:5:
---- editor::bim::entities::families::tests::the_family_fields_read_the_authored_values_and_write_exactly_one_sparse_leaf stdout ----
thread 'editor::bim::entities::families::tests::the_family_fields_read_the_authored_values_and_write_exactly_one_sparse_leaf' (19060500) panicked at /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/std/src/sync/lazy_lock.rs:415:5:
---- editor::bim::entities::families::tests::a_family_is_a_library_entry_and_its_solids_are_its_children stdout ----
thread 'editor::bim::entities::families::tests::a_family_is_a_library_entry_and_its_solids_are_its_children' (19060498) panicked at /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/std/src/sync/lazy_lock.rs:415:5:
---- editor::bim::entities::families::tests::what_a_family_shows_is_inferred_and_a_broken_family_counts_its_issues stdout ----
thread 'editor::bim::entities::families::tests::what_a_family_shows_is_inferred_and_a_broken_family_counts_its_issues' (19060502) panicked at /rustc/9f36de775bc636c8e88c31a173c2bcb6995956a0/library/std/src/sync/lazy_lock.rs:415:5:
test result: FAILED. 0 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
error: test failed, to rerun pass `-p semio-s-artifact-bim-model-entities-families-tests --lib`
test editor::bim::entities::tests::every_kind_has_a_create_delete_and_rename_mutation ... FAILED
test editor::bim::entities::tests::every_create_and_delete_mutation_of_the_model_has_its_row ... FAILED
test editor::bim::entities::tests::authored_fields_with_a_mutation_write_it_and_the_rest_stay_read_only ... FAILED
test editor::bim::entities::tests::the_table_reads_every_entity_of_the_demo_model ... FAILED
test editor::bim::entities::tests::every_kind_creates_a_mutation_that_applies_and_the_library_comes_first ... FAILED
---- editor::bim::entities::tests::every_kind_has_a_create_delete_and_rename_mutation stdout ----
thread 'editor::bim::entities::tests::every_kind_has_a_create_delete_and_rename_mutation' (19060523) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️entities/🧪️tests/🔬️unit/📦️packages/🦀️rust/./././../../🦀️.rs:73:9:
---- editor::bim::entities::tests::every_create_and_delete_mutation_of_the_model_has_its_row stdout ----
thread 'editor::bim::entities::tests::every_create_and_delete_mutation_of_the_model_has_its_row' (19060520) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️entities/🧪️tests/🔬️unit/📦️packages/🦀️rust/./././../../🦀️.rs:82:56:
---- editor::bim::entities::tests::authored_fields_with_a_mutation_write_it_and_the_rest_stay_read_only stdout ----
thread 'editor::bim::entities::tests::authored_fields_with_a_mutation_write_it_and_the_rest_stay_read_only' (19060518) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️entities/🧪️tests/🔬️unit/📦️packages/🦀️rust/./././../../🦀️.rs:66:5:
---- editor::bim::entities::tests::the_table_reads_every_entity_of_the_demo_model stdout ----
thread 'editor::bim::entities::tests::the_table_reads_every_entity_of_the_demo_model' (19060527) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️entities/🧪️tests/🔬️unit/📦️packages/🦀️rust/./././../../🦀️.rs:28:17:
---- editor::bim::entities::tests::every_kind_creates_a_mutation_that_applies_and_the_library_comes_first stdout ----
thread 'editor::bim::entities::tests::every_kind_creates_a_mutation_that_applies_and_the_library_comes_first' (19060522) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️entities/🧪️tests/🔬️unit/📦️packages/🦀️rust/./././../../🦀️.rs:117:36:
test result: FAILED. 8 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
error: test failed, to rerun pass `-p semio-s-artifact-bim-model-entities-tests --lib`
test mirror::editor::bim::commands::delete_selection::tests::one_removal_above_the_bound_is_refused_and_has_no_inverse ... FAILED
test mirror::editor::bim::commands::analyse_model::tests::the_analysis_is_stepped_with_progress_and_a_cancel_keeps_what_it_finished ... FAILED
test mirror::editor::bim::commands::analyse_model::tests::the_command_settles_the_session_and_changes_nothing_else ... FAILED
test mirror::editor::bim::commands::export_schedule_csv::tests::a_cancelled_job_leaves_the_session_correct_and_the_next_job_finishes ... FAILED
test mirror::editor::bim::commands::export_model::tests::the_job_reports_progress_in_bounded_steps_and_writes_the_same_file_for_every_format ... FAILED
test mirror::editor::bim::commands::export_schedule_csv::tests::the_job_reports_progress_in_bounded_steps_and_writes_the_same_file_as_the_one_shot_path ... FAILED
test mirror::editor::bim::commands::set_field::tests::an_invalid_value_unknown_field_or_read_only_parameter_is_refused_with_its_own_code ... FAILED
test mirror::editor::bim::commands::set_view::tests::bad_values_unknown_fields_and_missing_windows_are_refused_with_their_own_code ... FAILED
test mirror::editor::bim::commands::export_sheets::tests::cancelling_drops_the_pages_and_the_fraction_grows_with_the_work ... FAILED
test mirror::editor::bim::commands::export_sheets::tests::a_pdf_of_one_named_sheet_has_one_page ... FAILED
test mirror::editor::bim::commands::export_sheets::tests::the_svg_job_writes_the_first_sheet_or_the_one_it_names ... FAILED
test mirror::editor::bim::commands::export_sheets::tests::the_headings_follow_the_language_of_the_command ... FAILED
test mirror::editor::bim::commands::export_sheets::tests::the_pdf_job_analyses_in_bounded_steps_then_writes_a_page_per_sheet_and_equals_the_one_shot_file ... FAILED
---- mirror::editor::bim::commands::delete_selection::tests::one_removal_above_the_bound_is_refused_and_has_no_inverse stdout ----
thread 'mirror::editor::bim::commands::delete_selection::tests::one_removal_above_the_bound_is_refused_and_has_no_inverse' (19060631) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🪑️families/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../../../🎮️commands/🗑️delete-selection/🧪️tests/🔬️unit
---- mirror::editor::bim::commands::analyse_model::tests::the_analysis_is_stepped_with_progress_and_a_cancel_keeps_what_it_finished stdout ----
thread 'mirror::editor::bim::commands::analyse_model::tests::the_analysis_is_stepped_with_progress_and_a_cancel_keeps_what_it_finished' (19060595) panicked at semio-framework-value-retirement-0.1.0/../../🎮️controlled/🦀️.rs:398:9:
---- mirror::editor::bim::commands::analyse_model::tests::the_command_settles_the_session_and_changes_nothing_else stdout ----
thread 'mirror::editor::bim::commands::analyse_model::tests::the_command_settles_the_session_and_changes_nothing_else' (19060596) panicked at semio-framework-value-retirement-0.1.0/../../🎮️controlled/🦀️.rs:398:9:
---- mirror::editor::bim::commands::export_schedule_csv::tests::a_cancelled_job_leaves_the_session_correct_and_the_next_job_finishes stdout ----
thread 'mirror::editor::bim::commands::export_schedule_csv::tests::a_cancelled_job_leaves_the_session_correct_and_the_next_job_finishes' (19060677) panicked at semio-framework-value-retirement-0.1.0/../../🎮️controlled/🦀️.rs:398:9:
---- mirror::editor::bim::commands::export_model::tests::the_job_reports_progress_in_bounded_steps_and_writes_the_same_file_for_every_format stdout ----
thread 'mirror::editor::bim::commands::export_model::tests::the_job_reports_progress_in_bounded_steps_and_writes_the_same_file_for_every_format' (19060654) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🪑️families/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../../../🎮️commands/📤️export-model/🧪�
---- mirror::editor::bim::commands::export_schedule_csv::tests::the_job_reports_progress_in_bounded_steps_and_writes_the_same_file_as_the_one_shot_path stdout ----
thread 'mirror::editor::bim::commands::export_schedule_csv::tests::the_job_reports_progress_in_bounded_steps_and_writes_the_same_file_as_the_one_shot_path' (19060689) panicked at semio-framework-value-retirement-0.1.0/../../🎮️controlled/🦀️.rs:398:9:
---- mirror::editor::bim::commands::set_field::tests::an_invalid_value_unknown_field_or_read_only_parameter_is_refused_with_its_own_code stdout ----
thread 'mirror::editor::bim::commands::set_field::tests::an_invalid_value_unknown_field_or_read_only_parameter_is_refused_with_its_own_code' (19060716) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🪑️families/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../../../🎮️commands/🩹️set-field/🧪️tests/
---- mirror::editor::bim::commands::set_view::tests::bad_values_unknown_fields_and_missing_windows_are_refused_with_their_own_code stdout ----
thread 'mirror::editor::bim::commands::set_view::tests::bad_values_unknown_fields_and_missing_windows_are_refused_with_their_own_code' (19060724) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🪑️families/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../../../🎮️commands/🪟️set-view/🧪️tests/🔬️
---- mirror::editor::bim::commands::export_sheets::tests::cancelling_drops_the_pages_and_the_fraction_grows_with_the_work stdout ----
thread 'mirror::editor::bim::commands::export_sheets::tests::cancelling_drops_the_pages_and_the_fraction_grows_with_the_work' (19060694) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🪑️families/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../../../🎮️commands/📄️export-sheets/🧪️tests/🔬️unit
---- mirror::editor::bim::commands::export_sheets::tests::a_pdf_of_one_named_sheet_has_one_page stdout ----
thread 'mirror::editor::bim::commands::export_sheets::tests::a_pdf_of_one_named_sheet_has_one_page' (19060692) panicked at semio-framework-value-retirement-0.1.0/../../🎮️controlled/🦀️.rs:398:9:
---- mirror::editor::bim::commands::export_sheets::tests::the_svg_job_writes_the_first_sheet_or_the_one_it_names stdout ----
thread 'mirror::editor::bim::commands::export_sheets::tests::the_svg_job_writes_the_first_sheet_or_the_one_it_names' (19060698) panicked at semio-framework-value-retirement-0.1.0/../../🎮️controlled/🦀️.rs:398:9:
---- mirror::editor::bim::commands::export_sheets::tests::the_headings_follow_the_language_of_the_command stdout ----
thread 'mirror::editor::bim::commands::export_sheets::tests::the_headings_follow_the_language_of_the_command' (19060695) panicked at semio-framework-value-retirement-0.1.0/../../🎮️controlled/🦀️.rs:398:9:
---- mirror::editor::bim::commands::export_sheets::tests::the_pdf_job_analyses_in_bounded_steps_then_writes_a_page_per_sheet_and_equals_the_one_shot_file stdout ----
thread 'mirror::editor::bim::commands::export_sheets::tests::the_pdf_job_analyses_in_bounded_steps_then_writes_a_page_per_sheet_and_equals_the_one_shot_file' (19060697) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🪑️families/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../../../🎮️commands/📄️export
test result: FAILED. 93 passed; 13 failed; 0 ignored; 0 measured; 0 filtered out; finished in 711.70s
error: test failed, to rerun pass `-p semio-s-artifact-bim-model-families-tests --lib`
test mirror::standards::v1::subsets::any::io::export::energy::tests::the_committed_files_are_the_current_export ... FAILED
test mirror::render::world::tests::the_committed_fixture_is_the_scene_vector_the_three_oracle_measures ... FAILED
test mirror::standards::v1::subsets::any::io::export::energy::tests::the_house_is_written_with_its_roof_space_floating_and_everything_else_conditioned ... FAILED
---- mirror::standards::v1::subsets::any::io::export::energy::tests::the_committed_files_are_the_current_export stdout ----
thread 'mirror::standards::v1::subsets::any::io::export::energy::tests::the_committed_files_are_the_current_export' (19091491) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/🧬️families/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../../../🚪️io/📤️export/🔋️energy/🧪️tests
---- mirror::render::world::tests::the_committed_fixture_is_the_scene_vector_the_three_oracle_measures stdout ----
thread 'mirror::render::world::tests::the_committed_fixture_is_the_scene_vector_the_three_oracle_measures' (19091424) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/🧬️families/📦️packages/🦀️rust/🪞️mirror/././../../../../../../../../🖌️render/🧊️world/🧪️tests/🔬️unit/🦀️.rs:179:9:
---- mirror::standards::v1::subsets::any::io::export::energy::tests::the_house_is_written_with_its_roof_space_floating_and_everything_else_conditioned stdout ----
thread 'mirror::standards::v1::subsets::any::io::export::energy::tests::the_house_is_written_with_its_roof_space_floating_and_everything_else_conditioned' (19091492) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/🧬️families/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../../../🚪️io/�
test result: FAILED. 66 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.00s
error: test failed, to rerun pass `-p semio-s-artifact-bim-model-family-tests --lib`
test mirror::editor::bim::chrome::tests::each_window_kind_gets_its_own_measures_with_stable_ids ... FAILED
error: test failed, to rerun pass `-p semio-s-artifact-bim-model-gestures-tests --lib`
test mirror::standards::v1::subsets::any::io::export::svg::style::tests::every_kind_of_view_has_its_own_kebab_case_class_and_the_style_sheet_sets_the_font_on_the_sheet ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::overrides_resolve_per_cell_and_the_ones_outside_the_grid_are_reported ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::the_curtain_layout_is_deterministic_and_empty_by_default ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::a_missing_type_leaves_one_cell_and_no_default_panel ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::the_grid_rule_of_the_wall_replaces_the_rule_of_its_type_and_lines_cut_unequal_cells ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::changing_a_storey_height_re_infers_exactly_the_curtain_walls_resolved_by_it ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::curtain_walls_resolve_extent_length_and_panel_grid ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::a_curtain_wall_depends_on_its_storey_and_the_storey_its_top_targets ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::model_graph::dirty::tests::a_node_whose_dependency_a_diff_changed_is_always_reported_touched ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::model_graph::incremental_tests::ceilings::ceilings_are_cache_transparent_warm_equals_cold_equals_uncached ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::model_graph::incremental_tests::ceilings::a_ceiling_drop_recomputes_its_solid_and_the_rooms_of_its_storey_and_nothing_else ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::model_graph::tests::a_selection_plans_only_its_kinds_and_their_ancestors ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::model_graph::incremental_tests::ceilings::a_diff_the_graph_does_not_read_is_gated_and_deleting_the_last_ceiling_removes_its_nodes ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::model_graph::dirty::tests::an_incremental_update_equals_a_fresh_inference_after_every_row_edit_and_back ... FAILED
---- mirror::standards::v1::subsets::any::io::export::svg::style::tests::every_kind_of_view_has_its_own_kebab_case_class_and_the_style_sheet_sets_the_font_on_the_sheet stdout ----
thread 'mirror::standards::v1::subsets::any::io::export::svg::style::tests::every_kind_of_view_has_its_own_kebab_case_class_and_the_style_sheet_sets_the_font_on_the_sheet' (19094793) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📈️incremental/📦️packages/🦀️rust/🪞️mirror/././././././././../../../../.
---- mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::overrides_resolve_per_cell_and_the_ones_outside_the_grid_are_reported stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::overrides_resolve_per_cell_and_the_ones_outside_the_grid_are_reported' (19094800) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📈️incremental/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🪞️cur
---- mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::the_curtain_layout_is_deterministic_and_empty_by_default stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::the_curtain_layout_is_deterministic_and_empty_by_default' (19094801) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📈️incremental/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🪞️curtain-layout/�
---- mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::a_missing_type_leaves_one_cell_and_no_default_panel stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::a_missing_type_leaves_one_cell_and_no_default_panel' (19094797) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📈️incremental/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🪞️curtain-layout/🧪�
---- mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::the_grid_rule_of_the_wall_replaces_the_rule_of_its_type_and_lines_cut_unequal_cells stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::the_grid_rule_of_the_wall_replaces_the_rule_of_its_type_and_lines_cut_unequal_cells' (19094803) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📈️incremental/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../..
---- mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::changing_a_storey_height_re_infers_exactly_the_curtain_walls_resolved_by_it stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::changing_a_storey_height_re_infers_exactly_the_curtain_walls_resolved_by_it' (19094798) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📈️incremental/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🪞
---- mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::curtain_walls_resolve_extent_length_and_panel_grid stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::curtain_walls_resolve_extent_length_and_panel_grid' (19094799) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📈️incremental/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🪞️curtain-layout/🧪️
---- mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::a_curtain_wall_depends_on_its_storey_and_the_storey_its_top_targets stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::curtain_layout::tests::a_curtain_wall_depends_on_its_storey_and_the_storey_its_top_targets' (19094796) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📈️incremental/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🪞️curta
---- mirror::standards::v1::subsets::any::schema::inferences::model_graph::dirty::tests::a_node_whose_dependency_a_diff_changed_is_always_reported_touched stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::model_graph::dirty::tests::a_node_whose_dependency_a_diff_changed_is_always_reported_touched' (19094805) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📈️incremental/📦️packages/🦀️rust/🪞️mirror/././././././././../../../../../🎯️dirt
---- mirror::standards::v1::subsets::any::schema::inferences::model_graph::incremental_tests::ceilings::ceilings_are_cache_transparent_warm_equals_cold_equals_uncached stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::model_graph::incremental_tests::ceilings::ceilings_are_cache_transparent_warm_equals_cold_equals_uncached' (19094817) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📈️incremental/📦️packages/🦀️rust/🪞️mirror/./././././././../../../🦀�
---- mirror::standards::v1::subsets::any::schema::inferences::model_graph::incremental_tests::ceilings::a_ceiling_drop_recomputes_its_solid_and_the_rooms_of_its_storey_and_nothing_else stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::model_graph::incremental_tests::ceilings::a_ceiling_drop_recomputes_its_solid_and_the_rooms_of_its_storey_and_nothing_else' (19094812) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📈️incremental/📦️packages/🦀️rust/🪞️mirror/././././././
---- mirror::standards::v1::subsets::any::schema::inferences::model_graph::tests::a_selection_plans_only_its_kinds_and_their_ancestors stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::model_graph::tests::a_selection_plans_only_its_kinds_and_their_ancestors' (19097518) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📈️incremental/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../🔬️unit/🦀️.rs:147:5:
---- mirror::standards::v1::subsets::any::schema::inferences::model_graph::incremental_tests::ceilings::a_diff_the_graph_does_not_read_is_gated_and_deleting_the_last_ceiling_removes_its_nodes stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::model_graph::incremental_tests::ceilings::a_diff_the_graph_does_not_read_is_gated_and_deleting_the_last_ceiling_removes_its_nodes' (19094814) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📈️incremental/📦️packages/🦀️rust/🪞️mirror/././.
---- mirror::standards::v1::subsets::any::schema::inferences::model_graph::dirty::tests::an_incremental_update_equals_a_fresh_inference_after_every_row_edit_and_back stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::model_graph::dirty::tests::an_incremental_update_equals_a_fresh_inference_after_every_row_edit_and_back' (19094806) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📈️incremental/📦️packages/🦀️rust/🪞️mirror/././././././././../../../../../
test result: FAILED. 117 passed; 14 failed; 1 ignored; 0 measured; 0 filtered out; finished in 74.69s
error: test failed, to rerun pass `-p semio-s-artifact-bim-model-incremental-tests --lib`
test standards::v1::subsets::any::schema::inferences::rule_results::component::tests::the_width_of_a_room_is_the_short_side_of_the_rectangle_with_its_area_and_perimeter ... FAILED
---- standards::v1::subsets::any::schema::inferences::rule_results::component::tests::the_width_of_a_room_is_the_short_side_of_the_rectangle_with_its_area_and_perimeter stdout ----
thread 'standards::v1::subsets::any::schema::inferences::rule_results::component::tests::the_width_of_a_room_is_the_short_side_of_the_rectangle_with_its_area_and_perimeter' (19108690) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🗺️plan-linework/📦️packages/🦀️rust/./././././././../../../⚖️rule-results/🧪️tests/🔬️unit/🦀�
test result: FAILED. 19 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
error: test failed, to rerun pass `-p semio-s-artifact-bim-model-plan-linework --lib`
test standards::v1::subsets::any::io::export::sheets::pdf::tests::the_file_is_deterministic ... FAILED
test standards::v1::subsets::any::io::export::sheets::pdf::tests::every_page_prints_the_title_block_the_captions_and_the_revision_table_as_text ... FAILED
test standards::v1::subsets::any::io::export::sheets::pdf::tests::the_pages_stream_in_the_order_they_are_given ... FAILED
test standards::v1::subsets::any::io::export::sheets::pdf::tests::every_viewport_clips_to_its_window_and_paints_a_drawing ... FAILED
test standards::v1::subsets::any::io::export::sheets::pdf::tests::the_set_is_one_pdf_with_one_page_per_sheet_at_the_size_of_its_paper ... FAILED
---- standards::v1::subsets::any::io::export::sheets::pdf::tests::the_file_is_deterministic stdout ----
thread 'standards::v1::subsets::any::io::export::sheets::pdf::tests::the_file_is_deterministic' (19108932) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📄️sheets/📦️packages/🦀️rust/././././././../../📖️pdf/🧪️tests/🔬️unit/🦀️.rs:31:109:
---- standards::v1::subsets::any::io::export::sheets::pdf::tests::every_page_prints_the_title_block_the_captions_and_the_revision_table_as_text stdout ----
thread 'standards::v1::subsets::any::io::export::sheets::pdf::tests::every_page_prints_the_title_block_the_captions_and_the_revision_table_as_text' (19108929) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📄️sheets/📦️packages/🦀️rust/././././././../../📖️pdf/🧪️tests/🔬️unit/🦀️.rs:31:109:
---- standards::v1::subsets::any::io::export::sheets::pdf::tests::the_pages_stream_in_the_order_they_are_given stdout ----
thread 'standards::v1::subsets::any::io::export::sheets::pdf::tests::the_pages_stream_in_the_order_they_are_given' (19108933) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📄️sheets/📦️packages/🦀️rust/././././././../../📖️pdf/🧪️tests/🔬️unit/🦀️.rs:31:109:
---- standards::v1::subsets::any::io::export::sheets::pdf::tests::every_viewport_clips_to_its_window_and_paints_a_drawing stdout ----
thread 'standards::v1::subsets::any::io::export::sheets::pdf::tests::every_viewport_clips_to_its_window_and_paints_a_drawing' (19108930) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📄️sheets/📦️packages/🦀️rust/././././././../../📖️pdf/🧪️tests/🔬️unit/🦀️.rs:31:109:
---- standards::v1::subsets::any::io::export::sheets::pdf::tests::the_set_is_one_pdf_with_one_page_per_sheet_at_the_size_of_its_paper stdout ----
thread 'standards::v1::subsets::any::io::export::sheets::pdf::tests::the_set_is_one_pdf_with_one_page_per_sheet_at_the_size_of_its_paper' (19108934) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📄️sheets/📦️packages/🦀️rust/././././././../../📖️pdf/🧪️tests/🔬️unit/🦀️.rs:31:109:
test result: FAILED. 1 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.44s
error: test failed, to rerun pass `-p semio-s-artifact-bim-model-sheets --lib`
test mirror::standards::v1::subsets::any::io::bcf::tests::the_committed_container_is_the_current_export_of_the_frame ... FAILED
---- mirror::standards::v1::subsets::any::io::bcf::tests::the_committed_container_is_the_current_export_of_the_frame stdout ----
thread 'mirror::standards::v1::subsets::any::io::bcf::tests::the_committed_container_is_the_current_export_of_the_frame' (19110065) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🏢️storey-levels/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../../🚪️io/💬️bcf/🧪️tests/🔬️unit/🦀️.rs:221:5:
test result: FAILED. 24 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
error: test failed, to rerun pass `-p semio-s-artifact-bim-model-storey-levels --lib`
test mirror::standards::v1::subsets::any::io::import::ifc::zoning::tests::export_import_export_of_a_zoned_model_is_byte_stable ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::quantities::tests::a_ramp_measures_its_path_strip_rise_slab_walking_surface_and_mass ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::quantities::tests::the_subject_reproduces_the_third_party_oracle_table ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::schedules::tests_graph::a_rename_recomputes_only_the_schedules_that_list_the_renamed_element ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::schedules::tests_graph::a_quantity_edit_reaches_the_schedule_through_the_gate_and_spares_the_schedules_it_does_not_feed ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::schedules::tests_table::the_oracle_json_marks_the_empty_cell_null_and_texts_and_numbers_by_their_type ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::schedules::tests_table::the_room_and_door_and_window_presets_infer_one_item_per_element ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::zones::tests::creating_and_deleting_a_scheme_adds_and_removes_only_its_own_totals ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::spaces::tests::the_subject_reproduces_the_oracle_table_of_the_rooms_after_the_ceiling_edits ... FAILED
test mirror::standards::v1::subsets::any::schema::inferences::spaces::tests::the_subject_reproduces_the_third_party_oracle_table ... FAILED
---- mirror::standards::v1::subsets::any::io::import::ifc::zoning::tests::export_import_export_of_a_zoned_model_is_byte_stable stdout ----
thread 'mirror::standards::v1::subsets::any::io::import::ifc::zoning::tests::export_import_export_of_a_zoned_model_is_byte_stable' (19110171) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛝️ramp-runs/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././././../../../../../../../../🚪️io/📥️import/🏗️ifc/🏘
---- mirror::standards::v1::subsets::any::schema::inferences::quantities::tests::a_ramp_measures_its_path_strip_rise_slab_walking_surface_and_mass stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::quantities::tests::a_ramp_measures_its_path_strip_rise_slab_walking_surface_and_mass' (19110442) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛝️ramp-runs/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🧮️quantities/🧪️te
---- mirror::standards::v1::subsets::any::schema::inferences::quantities::tests::the_subject_reproduces_the_third_party_oracle_table stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::quantities::tests::the_subject_reproduces_the_third_party_oracle_table' (19110460) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛝️ramp-runs/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🧮️quantities/🧪️tests/🔬️uni
---- mirror::standards::v1::subsets::any::schema::inferences::schedules::tests_graph::a_rename_recomputes_only_the_schedules_that_list_the_renamed_element stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::schedules::tests_graph::a_rename_recomputes_only_the_schedules_that_list_the_renamed_element' (19110536) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛝️ramp-runs/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../📋️schedules/�
---- mirror::standards::v1::subsets::any::schema::inferences::schedules::tests_graph::a_quantity_edit_reaches_the_schedule_through_the_gate_and_spares_the_schedules_it_does_not_feed stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::schedules::tests_graph::a_quantity_edit_reaches_the_schedule_through_the_gate_and_spares_the_schedules_it_does_not_feed' (19110530) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛝️ramp-runs/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../.
---- mirror::standards::v1::subsets::any::schema::inferences::schedules::tests_table::the_oracle_json_marks_the_empty_cell_null_and_texts_and_numbers_by_their_type stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::schedules::tests_table::the_oracle_json_marks_the_empty_cell_null_and_texts_and_numbers_by_their_type' (19112162) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛝️ramp-runs/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../📋️sch
---- mirror::standards::v1::subsets::any::schema::inferences::schedules::tests_table::the_room_and_door_and_window_presets_infer_one_item_per_element stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::schedules::tests_table::the_room_and_door_and_window_presets_infer_one_item_per_element' (19112274) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛝️ramp-runs/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../📋️schedules/🧪️
---- mirror::standards::v1::subsets::any::schema::inferences::zones::tests::creating_and_deleting_a_scheme_adds_and_removes_only_its_own_totals stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::zones::tests::creating_and_deleting_a_scheme_adds_and_removes_only_its_own_totals' (19112843) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛝️ramp-runs/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🏘️zones/🧪️tests/🔬
---- mirror::standards::v1::subsets::any::schema::inferences::spaces::tests::the_subject_reproduces_the_oracle_table_of_the_rooms_after_the_ceiling_edits stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::spaces::tests::the_subject_reproduces_the_oracle_table_of_the_rooms_after_the_ceiling_edits' (19112736) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛝️ramp-runs/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🏠️spaces/🧪�
---- mirror::standards::v1::subsets::any::schema::inferences::spaces::tests::the_subject_reproduces_the_third_party_oracle_table stdout ----
thread 'mirror::standards::v1::subsets::any::schema::inferences::spaces::tests::the_subject_reproduces_the_third_party_oracle_table' (19112748) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛝️ramp-runs/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../🏠️spaces/🧪️tests/🔬️unit/🦀�
test result: FAILED. 153 passed; 10 failed; 0 ignored; 0 measured; 0 filtered out; finished in 92.94s
error: test failed, to rerun pass `-p semio-s-artifact-bim-model-tests-3 --lib`
test mirror::render::envelope::tests::the_scale_is_monotone_from_the_blue_channel_to_the_red_channel ... FAILED
test mirror::standards::v1::subsets::any::io::export::sheets::tests::the_committed_room_files_are_the_current_export ... FAILED
test mirror::standards::v1::subsets::any::io::export::sheets::tests::the_pdf_of_the_set_has_one_page_per_sheet_and_the_pdf_of_one_sheet_one_page ... FAILED
test mirror::standards::v1::subsets::any::io::export::svg::projection::tests::the_sampled_poche_area_of_curved_regions_agrees_with_the_closed_form_of_the_bulges ... FAILED
test mirror::standards::v1::subsets::any::io::export::svg::projection::tests::the_subject_report_equals_the_table_the_lxml_and_shapely_oracle_measured_from_the_committed_file ... FAILED
---- mirror::render::envelope::tests::the_scale_is_monotone_from_the_blue_channel_to_the_red_channel stdout ----
thread 'mirror::render::envelope::tests::the_scale_is_monotone_from_the_blue_channel_to_the_red_channel' (19113833) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././../../../../../../../🖌️render/🌡️envelope/🧪️tests/🔬️unit/🦀️.rs:68:5:
---- mirror::standards::v1::subsets::any::io::export::sheets::tests::the_committed_room_files_are_the_current_export stdout ----
thread 'mirror::standards::v1::subsets::any::io::export::sheets::tests::the_committed_room_files_are_the_current_export' (19113905) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../../🚪️io/📤️export/📄️sheets/🧪️tests/🔬️unit/🦀️.
---- mirror::standards::v1::subsets::any::io::export::sheets::tests::the_pdf_of_the_set_has_one_page_per_sheet_and_the_pdf_of_one_sheet_one_page stdout ----
thread 'mirror::standards::v1::subsets::any::io::export::sheets::tests::the_pdf_of_the_set_has_one_page_per_sheet_and_the_pdf_of_one_sheet_one_page' (19113907) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././././././../../../../../../../🚪️io/📤️export/📄️sheets/🧪�
---- mirror::standards::v1::subsets::any::io::export::svg::projection::tests::the_sampled_poche_area_of_curved_regions_agrees_with_the_closed_form_of_the_bulges stdout ----
thread 'mirror::standards::v1::subsets::any::io::export::svg::projection::tests::the_sampled_poche_area_of_curved_regions_agrees_with_the_closed_form_of_the_bulges' (19115044) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././././../../../../../../../🚪️io/📤️export/�
---- mirror::standards::v1::subsets::any::io::export::svg::projection::tests::the_subject_report_equals_the_table_the_lxml_and_shapely_oracle_measured_from_the_committed_file stdout ----
thread 'mirror::standards::v1::subsets::any::io::export::svg::projection::tests::the_subject_report_equals_the_table_the_lxml_and_shapely_oracle_measured_from_the_committed_file' (19115046) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././././././../../../../../../../🚪️io/�
test result: FAILED. 87 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 53.10s
error: test failed, to rerun pass `-p semio-s-artifact-bim-model-tests-5 --lib`
test mirror::editor::bim::entities::coordination::tests::issues_show_their_clash_and_viewpoint_and_comments_nest_under_their_issue ... FAILED
test mirror::editor::bim::entities::zoning::tests::editing_the_included_zones_takes_ids_or_names_and_refuses_a_zone_that_does_not_exist ... FAILED
test mirror::editor::bim::utilities::tests::every_utility_has_an_english_and_a_german_label_and_the_hotkeys_are_a_letter_or_shift_and_a_letter ... FAILED
test mirror::editor::bim::utilities::tests::the_windows_accept_their_tools_and_the_schedule_none ... FAILED
test mirror::editor::bim::modes::edit::windows::family::edit::tests::removing_a_parameter_a_formula_uses_is_applied_as_a_mutation_the_leaf_refuses ... FAILED
test mirror::standards::v1::subsets::any::io::export::gltf::tests::the_committed_house_file_is_the_current_export ... FAILED
test mirror::standards::v1::subsets::any::io::export::svg::tests::the_committed_components_file_is_the_current_export ... FAILED
test mirror::standards::v1::subsets::any::io::export::svg::tests::a_plan_with_annotations_gets_an_annotation_layer_and_a_plan_without_gets_none ... FAILED
test mirror::standards::v1::subsets::any::io::import::ifc::attach::tests::walls_under_ceilings_and_on_slabs_get_their_attach_back_exactly ... FAILED
test mirror::standards::v1::subsets::any::io::export::svg::tests::the_committed_house_file_is_the_current_export ... FAILED
test mirror::standards::v1::subsets::any::io::import::ifc::ceilings::tests::a_covering_that_is_not_a_ceiling_is_reported_not_imported ... FAILED
test mirror::standards::v1::subsets::any::io::import::ifc::ceilings::tests::an_untyped_ceiling_gets_a_single_layer_type_as_thick_as_its_sweep ... FAILED
test mirror::standards::v1::subsets::any::io::import::ifc::energy::tests::derived_property_rows_are_not_read_back_as_authored_properties ... FAILED
---- mirror::editor::bim::entities::coordination::tests::issues_show_their_clash_and_viewpoint_and_comments_nest_under_their_issue stdout ----
thread 'mirror::editor::bim::entities::coordination::tests::issues_show_their_clash_and_viewpoint_and_comments_nest_under_their_issue' (19115842) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪛️utilities/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../../🧩️entities/🤝️coordination/🧪️tests/🔬️unit/🦀️
---- mirror::editor::bim::entities::zoning::tests::editing_the_included_zones_takes_ids_or_names_and_refuses_a_zone_that_does_not_exist stdout ----
thread 'mirror::editor::bim::entities::zoning::tests::editing_the_included_zones_takes_ids_or_names_and_refuses_a_zone_that_does_not_exist' (19115899) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪛️utilities/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/././././../../../../../../🧩️entities/🏘️zoning/🧪️tests/🔬️unit/🦀️.
---- mirror::editor::bim::utilities::tests::every_utility_has_an_english_and_a_german_label_and_the_hotkeys_are_a_letter_or_shift_and_a_letter stdout ----
thread 'mirror::editor::bim::utilities::tests::every_utility_has_an_english_and_a_german_label_and_the_hotkeys_are_a_letter_or_shift_and_a_letter' (19115915) panicked at 🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪛️utilities/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/./././../../../🦀️.rs:38:9:
```
## Infra
```
99 - pub fn original_refusal_transfer_demand(source:&Option<ValueError>)->crate::RetirementDemand{if source.is_none(){Default::default()}else{crate::RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<ValueError>>(),depth:1,..Default::default()}}}
99 + pub fn original_refusal_transfer_demand(source:&Option<ValueError>)->crate::RetirementDemand{if source.is_none(){Default::default()}else{crate::RetirementDemand{copy_bytes:2*size_of::<Option<ValueError>>(),depth:1,..Default::default()}}}
 --> semio-framework-value-retirement-0.1.0/../../../⚠️refusal/♻️retirement/🦀️.rs:8:55
  --> semio-framework-value-retirement-0.1.0/../../../⚠️refusal/♻️retirement/🦀️.rs:19:254
19 -  fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,ValueError>{if self.original.as_ref().is_some_and(|original|!original.terminal_is_empty()){return Err(transaction_refusal())}Ok(if self.original.is_some(){crate::RetirementDemand{copy_bytes:std::mem::size_of::<Option<crate::NativeAl
19 +  fn next_demand(&self,_:usize)->Result<crate::RetirementDemand,ValueError>{if self.original.as_ref().is_some_and(|original|!original.terminal_is_empty()){return Err(transaction_refusal())}Ok(if self.original.is_some(){crate::RetirementDemand{copy_bytes:size_of::<Option<crate::NativeAllocationTr
  --> semio-framework-value-retirement-0.1.0/../../../⚠️refusal/♻️retirement/🦀️.rs:22:85
  --> semio-framework-value-retirement-0.1.0/../../../⚠️refusal/♻️retirement/🦀️.rs:29:84
[repo cargo] units: 787 in total, 0 local hits, 0 fetched from the fleet (0 served from the lane seed), 787 compiled here, 0 offloaded to other machines, 0 build scripts served
```

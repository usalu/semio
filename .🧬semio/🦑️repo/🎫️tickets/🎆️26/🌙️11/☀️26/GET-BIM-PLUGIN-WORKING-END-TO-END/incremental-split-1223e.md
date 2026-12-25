# 📈️ Split of the `incremental-tests` crate (folded into `converge-1223e-*`)

The layout inference tests moved to the new crate `semio-s-artifact-bim-model-layout-tests` (`🧬️schema/💡️inferences/📐️layouts/🧪️tests/🔬️unit`). No test file changed; only the mounts moved. Module paths and function names are identical before and after (compared by script: 162 before, 162 after). Nothing was compiled or run.

Before: all 162 in `incremental-tests`. After:

| Crate after | Tests |
| --- | --- |
| `incremental-tests` | 82 |
| `layout-tests` | 80 |

## `incremental-tests`: `io::export::svg::path::tests` (8)

- `a_bulge_becomes_an_arc_whose_flags_follow_its_sign_and_size`
- `arcs_are_detected_only_on_the_segments_that_are_drawn`
- `coordinates_snap_to_a_micrometre_of_paper_without_negative_zero`
- `rings_and_paths_measure_like_the_shoelace_and_the_euclidean_length`
- `straight_paths_are_move_and_line_commands_and_closed_ones_end_in_z`
- `the_arc_flags_reproduce_the_midpoint_of_the_bulge_by_the_svg_endpoint_conversion`
- `the_closing_segment_of_a_ring_uses_the_bulge_of_the_last_vertex`
- `the_frame_scales_to_paper_millimetres_and_flips_north_up`

## `incremental-tests`: `io::export::svg::style::tests` (4)

- `every_kind_has_its_own_kebab_case_class`
- `every_kind_of_view_has_its_own_kebab_case_class_and_the_style_sheet_sets_the_font_on_the_sheet`
- `the_four_line_styles_have_a_class_a_rank_and_a_stroke_width_that_gets_lighter`
- `the_style_sheet_strokes_each_class_dashes_only_hidden_and_fills_only_cut_and_projection_regions`

## `incremental-tests`: `schema::authored::coverage::tests` (7)

- `clean_input_comes_back_bit_for_bit_with_its_arcs`
- `every_plate_covers_the_exact_area_in_parts_the_triangulation_fills`
- `nothing_is_left_of_a_line_a_covered_plate_or_numbers_that_are_not_finite`
- `one_prism_serves_every_layer_like_an_extrusion_of_its_own`
- `openings_beyond_the_edge_and_on_each_other_are_told_apart`
- `round_openings_that_touch_nothing_are_no_finding_beside_one_that_needs_resolving`
- `the_hull_is_counter_clockwise_and_empty_for_a_line`

## `incremental-tests`: `schema::inferences::model_graph::dirty::tests` (3)

- `a_diff_of_underlay_collections_only_touches_sheet_nodes_and_nothing_else`
- `a_node_whose_dependency_a_diff_changed_is_always_reported_touched`
- `an_incremental_update_equals_a_fresh_inference_after_every_row_edit_and_back`

## `incremental-tests`: `schema::inferences::model_graph::incremental_tests` (3)

- `a_change_nobody_recorded_is_walked_by_the_rows_it_differs_in`
- `one_wall_move_in_511_walls_and_64_windows_updates_in_under_15_ms`
- `syncing_the_settled_revision_costs_the_same_for_a_small_and_a_large_model`

## `incremental-tests`: `schema::inferences::model_graph::incremental_tests::annotations` (5)

- `a_diff_the_graph_does_not_read_is_gated_and_computes_no_annotation`
- `an_annotation_diff_is_not_gated_and_recomputes_only_the_annotation_nodes_that_read_it`
- `annotations_are_cache_transparent_warm_equals_cold_equals_uncached`
- `deleting_the_annotations_of_a_storey_removes_its_node_and_its_entry`
- `every_authored_input_of_an_annotation_recomputes_it_and_equals_a_fresh_inference`

## `incremental-tests`: `schema::inferences::model_graph::incremental_tests::ceilings` (4)

- `a_ceiling_drop_recomputes_its_solid_and_the_rooms_of_its_storey_and_nothing_else`
- `a_ceiling_type_edit_recomputes_the_solid_and_the_rooms_and_a_name_edit_neither`
- `a_diff_the_graph_does_not_read_is_gated_and_deleting_the_last_ceiling_removes_its_nodes`
- `ceilings_are_cache_transparent_warm_equals_cold_equals_uncached`

## `incremental-tests`: `schema::inferences::model_graph::incremental_tests::coordination` (6)

- `a_clash_set_diff_recomputes_only_its_set_and_no_solid_or_probe`
- `a_diff_the_graph_does_not_read_computes_nothing_of_the_coordination`
- `clash_sets_and_rules_are_cache_transparent_warm_equals_cold_equals_uncached`
- `deleting_the_last_clash_set_and_rule_removes_their_nodes_and_entries`
- `moving_a_beam_rebuilds_its_probe_and_the_sets_that_pick_it_and_moves_the_clash`
- `the_plan_is_topological_and_names_only_planned_parents_for_the_coordination_selections`

## `incremental-tests`: `schema::inferences::model_graph::incremental_tests::demand` (5)

- `a_full_read_after_a_partial_demand_misses_no_kind`
- `an_edit_between_two_slices_makes_an_open_run_unreadable_until_the_next_render`
- `any_edit_sequence_under_demand_equals_a_fresh_inference`
- `one_wall_edit_after_an_unfinished_run_hashes_only_its_dependants`
- `one_wall_edit_on_the_house_computes_the_neighbourhood_first_and_nothing_twice`

## `incremental-tests`: `schema::inferences::model_graph::incremental_tests::sheets` (6)

- `a_diff_the_graph_does_not_read_is_gated_and_computes_no_sheet`
- `a_model_edit_that_changes_a_drawn_view_recomputes_the_sheet_that_places_it`
- `a_sheet_diff_recomputes_only_its_sheet_and_no_view`
- `a_viewport_diff_recomputes_the_sheet_that_holds_it_and_equals_a_fresh_inference`
- `deleting_the_last_sheet_removes_its_node_and_its_entry`
- `sheets_are_cache_transparent_warm_equals_cold_equals_uncached`

## `incremental-tests`: `schema::inferences::model_graph::incremental_tests::wall_depth` (5)

- `a_roof_edit_recomputes_its_surface_and_the_walls_attached_to_it_and_nothing_else`
- `a_slab_edit_moves_the_base_of_the_wall_that_stands_on_it_and_its_sweep`
- `an_edit_of_a_wall_that_attaches_to_nothing_computes_no_surface_and_a_foreign_diff_is_gated`
- `attached_walls_are_cache_transparent_warm_equals_cold_equals_uncached`
- `deleting_the_last_attached_wall_removes_the_surface_nodes`

## `incremental-tests`: `schema::inferences::model_graph::session::tests` (14)

- `a_cancelled_run_keeps_the_finished_nodes_and_leaves_the_inference_untouched`
- `a_cancelled_run_that_never_stepped_leaves_the_session_settled`
- `a_cancelled_update_unsettles_the_session_so_a_gated_diff_cannot_serve_stale_values`
- `a_change_no_recorded_diff_explains_walks_the_plan_and_matches_a_fresh_run`
- `a_finished_early_run_is_a_value_not_a_panic`
- `a_gated_run_is_done_without_a_step`
- `a_gated_sync_while_a_cold_run_is_in_flight_never_cancels_that_run`
- `a_recorded_diff_computes_only_what_it_touches`
- `a_recorded_edit_costs_one_read_only_comparison_and_no_clone_and_an_unexplained_change_one_clone`
- `a_run_another_run_overtook_is_dropped_and_changes_nothing`
- `a_stepped_run_reports_a_monotonic_progress_and_equals_a_fresh_inference`
- `a_synced_session_equals_a_fresh_inference_after_every_kind_of_edit`
- `stamped_sessions_and_displaced_projections_have_retirement_contracts`
- `the_settled_revision_is_answered_without_comparing_or_cloning_the_snapshot`

## `incremental-tests`: `schema::inferences::model_graph::tests` (12)

- `a_node_keeps_the_key_it_was_computed_for`
- `a_selection_plans_only_its_kinds_and_their_ancestors`
- `a_session_removes_the_entries_of_nodes_that_leave_the_graph`
- `a_session_update_equals_a_fresh_inference_after_every_kind_of_edit`
- `an_update_returns_the_stored_result_when_the_diff_touches_nothing_the_graph_reads`
- `every_projection_is_cache_transparent_warm_equals_cold_equals_uncached`
- `moving_a_window_recomputes_its_frame_its_host_wall_and_filler_only`
- `moving_one_wall_recomputes_only_its_neighbourhood`
- `the_graph_is_deterministic_and_the_empty_model_infers_the_default`
- `the_plan_is_topological_for_every_selection_and_names_only_planned_parents`
- `the_thin_projections_equal_the_whole_inference`
- `without_a_cache_the_engine_asks_for_no_dependency`

## `layout-tests`: `schema::inferences::curtain_layout::tests` (9)

- `a_curtain_wall_depends_on_its_storey_and_the_storey_its_top_targets`
- `a_missing_type_leaves_one_cell_and_no_default_panel`
- `changing_a_storey_height_re_infers_exactly_the_curtain_walls_resolved_by_it`
- `curtain_walls_resolve_extent_length_and_panel_grid`
- `overrides_resolve_per_cell_and_the_ones_outside_the_grid_are_reported`
- `the_curtain_layout_is_deterministic_and_empty_by_default`
- `the_edges_follow_the_rule`
- `the_grid_rule_of_the_wall_replaces_the_rule_of_its_type_and_lines_cut_unequal_cells`
- `the_panel_grid_rounds_up_and_never_drops_below_one`

## `layout-tests`: `schema::inferences::element_solids::outlines` (10)

- `a_curved_wall_with_slanted_ends_is_closed_and_keeps_to_its_curve`
- `a_section_and_an_envelope_keep_their_whole_area`
- `an_element_of_any_kind_without_a_body_has_a_finding_and_a_stand_in_in_both_views`
- `every_element_of_every_model_has_a_body_or_a_finding_and_a_stand_in`
- `every_element_of_the_shipped_and_fixture_models_has_its_body`
- `every_outline_gives_the_right_body_the_right_finding_or_a_stand_in`
- `the_flat_elements_of_every_model_keep_the_outline_they_were_drawn_with`
- `the_input_rules_refuse_the_outlines_the_solids_cannot_show`
- `the_region_of_a_slab_is_resolved_once_and_kept_when_only_its_height_moves`
- `the_shipped_models_measure_what_other_programs_measure`

## `layout-tests`: `schema::inferences::opening_frames::tests` (15)

- `a_door_sits_on_the_floor_and_swings_with_its_hand`
- `a_lower_storey_height_makes_a_window_cross_the_wall_top_and_a_higher_one_heals_it`
- `a_moved_opening_slides_along_its_host_and_overlap_follows_the_offsets`
- `a_window_on_a_line_host_resolves_type_size_sill_position_and_frame`
- `an_arc_host_places_the_opening_on_the_circle_with_the_tangent_frame`
- `an_opening_depends_on_its_host_and_the_cuts_of_its_siblings_and_a_host_on_its_layout`
- `every_placement_problem_is_reported_by_name`
- `explicit_size_and_sill_override_replace_the_type_values`
- `flipping_the_facing_turns_the_frame_half_a_turn_and_stays_right_handed`
- `moving_and_curving_the_host_axis_re_derives_every_frame_along_it`
- `the_faces_follow_the_location_line_and_the_facing`
- `the_field_is_deterministic_and_empty_for_an_empty_model`
- `the_host_extent_agrees_with_the_wall_layout_of_the_same_wall`
- `the_subject_reproduces_the_third_party_oracle_tables`
- `walls_above_stand_on_the_storey_stack_and_a_curtain_wall_host_uses_its_mullion_depth`

## `layout-tests`: `schema::inferences::sheet_layout::title_block::tests` (8)

- `a_narrow_frame_shrinks_the_block_to_its_width_and_a_low_one_to_its_height`
- `a_sheet_without_revisions_has_an_empty_table_of_no_height`
- `scales_are_listed_once_from_the_largest_scale_to_the_smallest`
- `the_cells_print_the_authored_fields_and_fall_back_to_what_the_sheet_shows`
- `the_cells_tile_the_block_without_gaps_or_overlap`
- `the_column_edges_split_the_table_in_the_shares_of_its_columns`
- `the_revision_table_grows_upward_from_the_title_block_one_row_per_revision`
- `the_title_block_sits_in_the_bottom_right_corner_of_the_frame`

## `layout-tests`: `schema::inferences::sheet_layout::windows::tests` (7)

- `a_crop_is_the_window_whatever_the_drawing_holds`
- `a_missing_or_tiny_drawing_leaves_a_window_of_at_least_ten_millimetres`
- `a_scale_of_one_to_n_draws_a_thousand_over_n_millimetres_per_metre`
- `an_uncropped_window_is_the_bounds_with_five_millimetres_of_air_at_the_scale`
- `the_frame_leaves_twenty_millimetres_at_the_binding_edge_and_ten_elsewhere`
- `the_label_is_the_authored_one_else_the_name_of_the_view`
- `the_window_scales_with_the_viewport_not_with_the_view`

## `layout-tests`: `schema::inferences::storey_levels::tests` (7)

- `a_height_edit_recomputes_the_storeys_above_and_nothing_else_and_a_material_edit_none`
- `absolute_levels_add_site_and_building_elevation`
- `dependency_covers_exactly_what_compute_reads`
- `every_storey_has_at_most_one_parent_in_its_own_building`
- `level_zero_is_the_datum_and_levels_stack_both_ways`
- `one_top_resolver_serves_every_constraint`
- `the_levels_are_deterministic_and_empty_by_default`

## `layout-tests`: `schema::inferences::wall_layout::attach::tests` (9)

- `a_missing_target_leaves_the_wall_at_the_storey_top_and_says_so`
- `a_top_below_the_base_is_lifted_and_reported`
- `a_wall_along_the_eave_keeps_a_flat_top`
- `a_wall_on_a_gable_end_follows_the_underside_of_the_roof`
- `elevation_edges_interpolate_extend_and_restrict`
- `the_base_follows_a_sloped_slab`
- `the_reference_graph_reports_a_loop_and_none_for_a_chain`
- `the_surface_node_is_a_parent_of_the_attached_wall_only`
- `where_the_target_does_not_reach_the_nearest_covered_height_is_held`

## `layout-tests`: `schema::inferences::wall_layout::tests` (15)

- `a_free_wall_footprint_equals_the_geometry_kernel_band`
- `a_layout_over_the_neighbourhood_equals_the_layout_over_the_whole_storey`
- `a_wall_is_resolved_by_its_storeys_and_the_bands_of_the_walls_it_touches`
- `changing_a_storey_height_re_infers_exactly_what_depends_on_it`
- `changing_one_wall_type_thickness_moves_its_neighbours_footprints_but_not_unrelated_walls`
- `degenerate_walls_get_no_footprint`
- `every_join_is_seen_from_both_walls`
- `freeing_a_wall_top_makes_it_independent_of_storey_heights`
- `layer_offsets_run_from_the_left_face_to_the_right_face`
- `moving_a_wall_into_contact_makes_its_band_a_parent_of_the_other`
- `the_footprints_of_joined_walls_tile_without_overlap_and_cover_the_union`
- `the_language_agnostic_cases_are_reproduced`
- `the_layout_is_deterministic`
- `walls_of_another_storey_never_join`
- `walls_resolve_base_top_thickness_and_quantities`

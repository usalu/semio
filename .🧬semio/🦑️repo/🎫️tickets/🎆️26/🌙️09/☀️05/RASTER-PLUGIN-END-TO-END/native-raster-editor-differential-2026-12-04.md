# Native Raster Editor Rerun

## Prior Failures That Passed

- `apply_filter_tests::a_filter_is_one_leaf_on_the_pixels_with_the_session_selection`
- `commands_fill_region_tests::the_session_selection_clips_only_fills_on_its_own_layer_and_target`
- `commands_fill_selection_tests::a_pixel_fill_is_one_leaf_with_the_session_colour_and_selection`
- `commands_flatten_layers_tests::flatten_preparation_is_cancellable_and_validates_the_name`
- `commands_flatten_layers_tests::flatten_preserves_the_composite_and_restores_every_original_layer`
- `commands_flatten_layers_tests::flatten_refuses_a_protected_descendant_without_changing_the_document`
- `commands_merge_down_tests::layer_baking_at_asset_capacity_publishes_and_restores_retained_history`
- `commands_merge_down_tests::merge_preserves_pixels_parent_siblings_shared_assets_and_exact_inverse`
- `commands_merge_down_tests::merge_refuses_ancestor_and_descendant_protection`
- `commands_merge_down_tests::unsupported_merge_and_cancel_leave_the_document_intact`
- `commands_paint_stroke_tests::the_session_selection_clips_only_strokes_on_its_own_layer_and_target`
- `unit_tests::a_demo_edit_archive_loads_back_through_the_document_archive_door`
- `unit_tests::raster_file_picker_imports_png_as_one_undoable_layer`
- `unit_tests::raster_labels_resolve_german_locale`
- `unit_tests::raster_labels_resolve_native_english_by_default`
- `unit_tests::raster_live_envelope_cancel_closes_retained_pages_without_publication`

## Current Failures

- `fill_tool_transactions::a_bucket_click_is_one_transaction_whose_seed_tolerance_and_colour_time_travel_edits_replay_exactly`
- `stroke_stream_transactions::a_host_fact_ends_the_open_stroke_with_zero_trace`
- `stroke_stream_transactions::a_streamed_stroke_is_one_row_holding_every_sample_and_its_ticks_never_touch_the_document`
- `unit_tests::flatten_retained_publication_restores_the_original_stack_through_history`
- `unit_tests::history_edit_inputs_resolve`
- `unit_tests::merge_down_retained_publication_keeps_other_layers_and_round_trips_history`
- `unit_tests::quick::conflict_history_edits_end_to_end`
- `unit_tests::quick::history_edits_end_to_end`
- `unit_tests::raster_import_media_appends_layer_from_incoming_image`
- `unit_tests::raster_live_envelope_submit_pump_swap_displaced_store_and_exact_ack_succeed`
- `unit_tests::selection_mask_retained_publication_survives_undo_and_redo`

The new run passed 104 of 115 cases. It includes a new exact bake-frame regression. Sixteen prior failures passed. History and conflict history now both reach replay and report the same wire extent refusal. Conflict history is the new failure in this run after the fixture root was corrected.

## Mask Registration and Host Rerun

The 20:03 UTC combined run completed 9 of 10 command tests, 71 of 115 editor tests, and 17 of 27 host tests. Four previously failing selection command tests passed once their fixture retained dispatch across pending work. The remaining command assertion treated spans from two cold-decoded snapshots as the same allocation. It now checks exact contents and distinct addresses. Forty-four editor tests failed at the same `maskFromSelection` registration check, before entering their bodies. The native factory and app registration proof now share `raster_mask_selection_contract()`, whose bounded worker grant includes the three units required to create and retain the output image. The host allocation-yield regression passed. The two host fixture audits record the corrections to the remaining host cases. The next combined run started at 20:39 UTC.

The Raster envelope fixture now drives the reactor worker explicitly, alongside checked maintenance and the envelope handoff. Each call receives a separate renewed original turn, as required by operations that can allocate or spend the rest of the preceding turn. The fixture cooperatively yields between turns and includes its final poll in a bounded-loop failure. This follows the framework envelope reactor law. The edit passed Rust parsing and awaits the native suite.

The 20:45 UTC rerun of 25 Raster neutral/schema test files plus the decoded-image composition file passed 160 tests and 931 assertions. It exercises independent schema checks and both the exact image and changed-pixel composition cases.

## Serial Backend Test Results

The 22:03 UTC combined run linked the editor test harness with `-Z no-parallel-backend` on that package. Command tests passed 10 of 10, editor tests 108 of 115, and owned-host tests 26 of 27. Startup accepted the same mask work contract in the factory and registration proof. The mask publication test, both live-envelope tests, labels, and the host-fact stroke case passed.

The seven editor failures separate into three history-wire extent refusals (bucket, quick history, and quick conflict history), two previous-event stock refusals during undo after successful bake, one streamed edit stalled in store publication, and one reserved media import stalled inside PNG ingress before a decoded candidate. Captured producer-owner history markers were absent, so the shared append refusal now logs its caller location and exact extent. Additional bounded diagnostics cover the other three failure paths without changing their grants. The next combined run started at 22:46 UTC.

The last owned-host failure expected a fault from a stale generation but gave the initializer no replacement slot identity. Its fixture now binds the old replacement, supplies the actual newer generation on the same slot and operation, and asserts cancellation, no candidate, and terminal-empty cleanup. This matches the initializer's existing staleness and retirement path.

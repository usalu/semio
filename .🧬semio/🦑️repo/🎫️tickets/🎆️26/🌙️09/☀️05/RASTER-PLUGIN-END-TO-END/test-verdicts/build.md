# raster-build verdicts on tests-1 (fixes written, not yet compiled)

X = the `✳️any` subset folder. Rows marked open are still with an agent or owner.

| Test | Wrong part | Cause, with file and line | What changed | Can a user notice it? |
| --- | --- | --- | --- | --- |
| raster-authoring-law-tests: `a_raster_document_edit_authors_applies_undoes_and_redoes_through_its_real_store` | open | | | |
| raster-command-tests: `select_pixels::tests::refinement_commands_match_neutral_vectors_and_undo_restores_the_prior_selection` | code | RasterSelectionSpans had no Drop, last page owner leaked (🧬️schema/🎯️selection/📦️coverage) | ColdRetire + Drop + hand-written RetireOwned | yes: memory leak |
| raster-diff: `layer_tree_delta::removal_inverse_reinserts_the_base_subtree_at_its_base_address` | open | | | |
| raster-diff: `layer_tree_delta::every_pair_of_moves_absorbs_to_the_sequential_result_and_inverts` | open | | | |
| raster-editor: `retained_commands::tests::pixel_semantic_routes_have_a_dedicated_schema_derived_resumable_contract` | open | | | |
| raster-editor: `resource_policy::tests::raster_mounted_pixel_policy_matches_closed_neutral_phases_without_increasing_caller_stock` | open | | | |
| raster-editor: `app::original_ephemeral::tests::real_raster_ephemeral_lanes_preserve_authored_values_and_original_roots` | open | | | |
| raster-editor-clipboard: `scanline::tests::asymmetric_scanlines_match_the_shared_coverage_fixture` | test | `RasterSelectionSpans::from_value` always refuses by design | uses `from_rows` | no |
| raster-editor-clipboard: `fragment::tests::oversized_metadata_refuses_without_moving_png` | harness | fixture source stock cannot fund decoder admission (14152 B vs 4096) | `OriginalWorkFixture::stock()` + `caller.finish()`; grants unchanged | no |
| raster-editor-clipboard: `encode::tests::png_output_is_funded_and_retires_its_source` | harness | fixture source stock cannot fund decoder admission (14152 B vs 4096) | `OriginalWorkFixture::stock()` + `caller.finish()`; grants unchanged | no |
| raster-editor-clipboard: `fragment::tests::original_png_moves_only_after_the_fragment_header_is_funded` | harness | fixture source stock cannot fund decoder admission (14152 B vs 4096) | `OriginalWorkFixture::stock()` + `caller.finish()`; grants unchanged | no |
| raster-editor-clipboard: `tests::full_layer_copy_encodes_and_closes_all_original_owners` | harness | fixture source stock cannot fund decoder admission (14152 B vs 4096) | `OriginalWorkFixture::stock()` + `caller.finish()`; grants unchanged | no |
| raster-editor-clipboard: `selected::tests::funded_rectangle_copies_coverage_and_retires_owned_pixels` | harness | fixture source stock cannot fund decoder admission (14152 B vs 4096) | `OriginalWorkFixture::stock()` + `caller.finish()`; grants unchanged | no |
| raster-editor-commands: `commands::paint_stroke::work::samples::tests::columns_preserve_serde_points_through_original_bounded_turns` | open | | | |
| raster-editor-commands-2-tests: `set_active_example::laws::empty_id_resolves_to_the_empty_document` | open | | | |
| raster-editor-commands-2-tests: `set_active_example::laws::emblem_study_switches_with_materialized_media` | asset | examples lacked `clipping` | added by geometry | yes: example switch failed |
| raster-editor-commands-2-tests: `set_active_example::laws::demo_example_document_carries_its_media_in_the_pool` | asset | examples lacked `clipping` | added by geometry | yes: example switch failed |
| raster-editor-commands-2-tests: `set_active_example::laws::switch_compares_document_and_materialized_asset_identity` | asset | examples lacked `clipping` | added by geometry | yes: example switch failed |
| raster-editor-geometry: `tests::every_other_geometry_command_undoes` | code, test | SelectionTransform built spans with `from_value`, which always refuses (geometry session) | `from_rows`, `into_parts()` | yes: every selection transform failed |
| raster-editor-geometry: `tests::a_selection_transform_moves_the_selection_with_the_pixels_and_undoes` | code, test | SelectionTransform built spans with `from_value`, which always refuses (geometry session) | `from_rows`, `into_parts()` | yes: every selection transform failed |
| raster-editor-layer-tests: `unit_tests::raster_refused_file_import_leaves_no_layer_or_asset` | code (framework, not yet compiled) | A refusing `work.step` returned `Err` out of the turn, so the operation never reached Fault/Retiring and spun (🔌️plugin/🧵️retained-command/🧵️retained-command-job/🦀️.rs:634, by reading) | A plain refusal now becomes the operation's own fault (`reducer_fault`) | yes, by reading: any refused command in any plugin would keep running |
| raster-editor-mounted-tests: `unit_tests::mounted_demo_archive_defaults_selection_on_its_funded_poll` | open | | | |
| raster-editor-mounted-tests: `unit_tests::mounted_example_switch_replaces_a_document_edited_by_a_stroke` | open | | | |
| raster-editor-mounted-tests: `unit_tests::mounted_boot_replays_the_demo_example_through_the_retained_route` | open | | | |
| raster-editor-panels: `panels::document::tests::rows_run_top_down_and_carry_the_reorder_payload` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::document::tests::closed_containers_stamp_totals_and_materialise_no_children` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::document::tests::host_windows_materialise_exactly_their_slice` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::document::tests::domain_bound_rows_carry_granularity_and_one_tree_binding` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::document::rename_tests::editable_rows_rename_in_place_and_locked_rows_do_not` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::inspection::colors::tests::colour_rows_offer_both_colours_their_commands_and_the_swatches` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::inspection::tests::inspector_adjustment_parameters_are_localized_bounded_live_controls` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::document::tests::oversized_document_stamps_totals_and_never_a_continuation_row` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::document::tests::artifact_panel_carries_no_command_rows_in_either_language` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::inspection::tests::inspector_layer_transform_controls_use_localized_commit_bindings` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::inspection::tests::inspector_exposes_semantic_selection_actions` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::inspection::tests::inspector_offers_document_sections_only_without_a_selection` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::inspection::tests::inspector_pixel_actions_match_the_neutral_semantic_contract` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::inspection::tests::inspector_projects_selected_properties_and_foreground_in_both_languages` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::inspection::tests::inspector_offers_every_other_group_as_a_keyboard_drop_target` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::inspection::tests::inspector_stages_every_filter_with_its_authoritative_amount_bounds` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::inspection::tests::inspector_protection_controls_follow_the_neutral_capabilities` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::document::tests::protected_tree_rows_remain_selectable_and_disable_structural_actions` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::inspection::tests::inspector_offers_localized_merge_only_for_supported_sibling_selection` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::inspection::tests::inspector_layer_actions_are_localized_and_protection_aware` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::masks::tests::mask_panel_keeps_disabled_masks_and_authors_semantic_controls` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-panels: `panels::inspection::tests::inspector_renders_a_masked_pixel_layer_within_the_list_and_document_capacities` | harness | UI value arena never registered (X/✏️editor/📌️panels/*/🧪️tests) | `UiArenaFixture::new()` added; testkit dev-dependency | no |
| raster-editor-scene-tests: `unit_tests::window_measures_expose_brush_eraser_and_bucket_option_groups` | code, test | unconfigured window got no measures (🖥️app `window_measures`); brush/eraser/bucket options moved to tool measures (🎭️modes/✏️edit/🛠️tools) | default config fallback; expectation: 3 utility measures → 2 window measures + tool measures. Rule: tools `measures`, composite window `utilities: Vec::new()` | yes: fresh window had no selection-merge and zoom controls |
| raster-editor-session: `config::tests::fill_tolerance_shared_vectors_round_trip_and_restore` | open | | | |
| raster-editor-session: `config::tests::mask_paint_config_shared_vectors_round_trip_and_restore` | open | | | |
| raster-editor-session: `config::tests::brush_style_shared_vectors_preserve_session_state_and_reject_invalid_values` | open | | | |
| raster-editor-session: `config::tests::raster_config_operation_op_text_round_trips_every_variant` | open | | | |
| raster-editor-session: `config::tests::selection_radius_stays_in_bounds_and_restores_exactly` | open | | | |
| raster-editor-session: `config::tests::session_filter_options_follow_neutral_bounds_and_restore_exactly` | open | | | |
| raster-editor-session: `config::tests::session_grid_settings_follow_neutral_values_and_restore_exactly` | open | | | |
| raster-editor-session: `config::tests::completed_selection_contract_round_trips_and_survives_style_changes` | open | | | |
| raster-editor-session: `config::initialization::tests::original_config_pack_restores_flat_coverage_and_retires_cancelled_prefixes` | open | | | |
| raster-editor-session: `config::preparation::tests::large_selection_uses_its_construction_proof_before_root_exchange` | open | | | |
| raster-editor-session: `config::preparation::tests::malformed_late_rows_refuse_during_original_construction` | open | | | |
| raster-editor-tests: `commands_flatten_layers_tests::merge_down_cancellation_settles_within_the_fixture_close_budget` | open | | | |
| raster-editor-tests: `commands_merge_down_tests::merge_preserves_pixels_parent_siblings_shared_assets_and_exact_inverse` | open | | | |
| raster-editor-tests: `commands_merge_layers_tests::a_merge_stays_within_its_stated_rounding_of_the_composite_view` | open | | | |
| raster-editor-tests: `commands_merge_layers_tests::a_merge_samples_on_the_pixel_grid_of_the_view` | open | | | |
| raster-editor-tests: `unit_tests::history_edit_inputs_resolve` | open | | | |
| raster-editor-tests: `commands_merge_down_tests::layer_baking_at_asset_capacity_publishes_and_restores_retained_history` | open | | | |
| raster-editor-tests: `unit_tests::quick::history_edits_end_to_end` | open | | | |
| raster-editor-wire-tests: `unit_tests::retained_route_dispositions_are_exact_and_exhaustive` | open | | | |
| raster-flatten-tests: `bake::laws::original_bake_cancellation_never_publishes_private_output` | open | | | |
| raster-flatten-tests: `bake::laws::original_bake_preserves_exact_raw_pixels_capacity_and_inverse_history` | open | | | |
| raster-io: `tests::composite_applies_persisted_mask_assets_and_linked_transforms` | test | job now counts nodes + 256-byte mask chunks, total known after planning | per turn at most 1 ending at completed==total; totals 3+15 / 1+6 (+1 mask). Old numbers match the unmounted 🧩️compositing/🗂️layers/📋️plan | no |
| raster-io-media-bridge: `composite_and_media::retained_composite::tests::original_composite_preserves_fixture_pixels_and_closes_every_cut` | code (not proven) | close of combined `CompositeData` likely exceeded the 32 KiB copy grant (🧩️composite-and-media/🧵️work) | split into job, retirement, output | yes if confirmed: export/flatten close never ends |
| raster-io-tests: `binary_tests::raster_owner_caps_and_all_mutation_variants_retire_one_owner_per_grant` | test | fixture paths resolved from companion crate; `icc` is base64 in receiving.json (its TS test says so); variant list lacked 5 variants | paths, base64 decode, variants added | no |
| raster-io-tests: `binary_tests::retained_adjustment_parameters_match_cold_apply_and_undo` | open | | | |
| raster-io-tests: `binary_tests::original_binary_replays_image_selection_and_pixel_samples` | test | fixture paths resolved from companion crate; `icc` is base64 in receiving.json (its TS test says so); variant list lacked 5 variants | paths, base64 decode, variants added | no |
| raster-io-tests: `binary_tests::retained_layer_clone_preserves_protection_during_history_replay` | test | fixture paths resolved from companion crate; `icc` is base64 in receiving.json (its TS test says so); variant list lacked 5 variants | paths, base64 decode, variants added | no |
| raster-io-tests: `binary_tests::retained_mask_mutations_match_cold_apply_and_undo` | test | fixture paths resolved from companion crate; `icc` is base64 in receiving.json (its TS test says so); variant list lacked 5 variants | paths, base64 decode, variants added | no |
| raster-io-tests: `binary_tests::retained_mask_keys_and_transforms_survive_clone_and_bounded_retirement` | test | fixture paths resolved from companion crate; `icc` is base64 in receiving.json (its TS test says so); variant list lacked 5 variants | paths, base64 decode, variants added | no |
| raster-io-tests: `io_binary_snapshot_tests::mask_asset_and_transform_round_trip_through_text_and_pack` | test | fixture paths resolved from companion crate; `icc` is base64 in receiving.json (its TS test says so); variant list lacked 5 variants | paths, base64 decode, variants added | no |
| raster-io-tests: `io_sqlite_snapshot_tests::sqlite_snapshot_raster_both_native_encodings_and_literal_child_identity` | test | fixture paths resolved from companion crate; `icc` is base64 in receiving.json (its TS test says so); variant list lacked 5 variants | paths, base64 decode, variants added | no |
| raster-io-tests: `io_sqlite_snapshot_tests::sqlite_snapshot_raster_cold_retirement_releases_atomic_large_strings` | test | fixture paths resolved from companion crate; `icc` is base64 in receiving.json (its TS test says so); variant list lacked 5 variants | paths, base64 decode, variants added | no |
| raster-io-tests: `io_sqlite_snapshot_tests::sqlite_snapshot_raster_actual_declaration_capability` | test | fixture paths resolved from companion crate; `icc` is base64 in receiving.json (its TS test says so); variant list lacked 5 variants | paths, base64 decode, variants added | no |
| raster-io-tests: `io_sqlite_snapshot_tests::sqlite_snapshot_raster_deep_flat_native_ownership_and_late_refusal` | test | fixture paths resolved from companion crate; `icc` is base64 in receiving.json (its TS test says so); variant list lacked 5 variants | paths, base64 decode, variants added | no |
| raster-io-tests: `io_sqlite_snapshot_tests::sqlite_snapshot_raster_four_phases_interior_large_copy_cancellation` | test | fixture paths resolved from companion crate; `icc` is base64 in receiving.json (its TS test says so); variant list lacked 5 variants | paths, base64 decode, variants added | no |
| raster-io-tests: `io_sqlite_snapshot_tests::sqlite_snapshot_raster_full_owned_entities_and_raw_words_both_encodings` | test | fixture paths resolved from companion crate; `icc` is base64 in receiving.json (its TS test says so); variant list lacked 5 variants | paths, base64 decode, variants added | no |
| raster-io-tests: `io_sqlite_snapshot_tests::sqlite_snapshot_raster_independent_all_domains_and_leaf_edits` | test | fixture paths resolved from companion crate; `icc` is base64 in receiving.json (its TS test says so); variant list lacked 5 variants | paths, base64 decode, variants added | no |
| raster-io-tests: `io_sqlite_snapshot_tests::sqlite_snapshot_raster_schema_relationships_and_exact_row_bound` | test | fixture paths resolved from companion crate; `icc` is base64 in receiving.json (its TS test says so); variant list lacked 5 variants | paths, base64 decode, variants added | no |
| raster-model: `io::text::snapshot::round_trip_tests::populated_document_round_trip_and_reparse_refusal_retire_snapshots` | asset | committed examples lacked `clipping` | added by geometry | yes: example did not load |
| raster-model-tests: `image_payload_tests::native::original_native_payload_cancels_at_every_actual_receiving_turn` | framework (open) | DslValue::Bytes has no tree kind in native-owned source (decode/owned/value/source:41) | nothing yet | unknown |
| raster-model-tests: `image_payload_tests::payload_native_receiving_and_canonical_bytes_match_image_and_serde` | framework (open) | DslValue::Bytes has no tree kind in native-owned source (decode/owned/value/source:41) | nothing yet | unknown |
| raster-model-tests: `selection_codec_tests::packed_coverage_read_codecs_match_the_independent_flat_vector` | open | fuel limit 1<<20 restored; need to be measured | nothing | unknown |
| raster-model-tests: `selection_builder_tests::packed_coverage_pages_preserve_flat_rows_and_close_with_four_kib_releases` | code | pages quoted as one cold owner | RasterSpanPage RetireOwned never cold; limit stays 4096 | yes: large selection release |
| raster-model-tests: `selection_receiving_tests::original_flat_coverage_receives_packed_pages` | open | | | |
| raster-tests: `model_boot_document_tests::default_document_boots_on_the_semio_demo_carrier` | asset | demo example lacked `clipping` | added by geometry | yes: example did not load |
| raster-tests: `model_boot_document_tests::only_a_registered_example_id_resolves_to_a_document` | open | | | |
| raster-tests: `model_boot_document_tests::the_demo_carrier_ships_real_media_sized_exactly_as_its_backdrop_declares` | asset | demo example lacked `clipping` | added by geometry | yes: example did not load |
| raster-tests: `mutations_tests::every_variant_round_trips_via_inverse` | open | | | |
| raster-tests: `stroke_history_tests::a_long_painting_session_saves_without_inverses_reopens_and_still_undoes` | framework (open) | relieve_displaced_pressure retires ≤16 steps per change (store history-fold:530); not measured | nothing yet | yes: long session cannot be saved |
| raster-tests: `stroke_history_tests::the_longest_stroke_saves_reopens_undoes_in_one_step_and_converges` | framework (open) | apply_command builds JSON of all forwards under 1<<24 identity ceiling (history-lane:90) | nothing yet | yes: longest stroke cannot be reopened |

## Second batch (editor, diff, mutations; not compiled)

| Test | Wrong part | Cause | What changed | Can a user notice it? |
| --- | --- | --- | --- | --- |
| UngroupLayer round trip + payload law | code, test | inverse rows undeclared; round_trip replayed inverses forward (store replays reversed) | `bounded: 4096`; NEW LIMIT: ungroup refuses over 1365 children (Rust and TS) | yes: very large groups |
| set_active_example empty_id, boot_document | code | background layer id was random | fixed id `background` | yes: history replay of an empty document |
| retained route contract | test | stroke leaf allows 131072 points | output bound 872645380 → 880386820 from fixture `maximumLeafPoints` | no |
| resource policy | test | framework grants maintenance 4096 items (its own test says so) | fixture split: maintenance 4096, close 64 | no |
| blend mode leaf | schema | option labels missing | EN/DE labels | yes: history edit input |
| paint_stroke samples | test | `1` vs `1.0` | compare as f64 | no |
| authoring law | test | raster wire is binary, not op + JSON | asserts exact `encode_op` bytes, decode, inverse DeleteLayer | no |
| write_pixel_region | CODE | region undo lost authored asset keys | regions only for content-keyed images, else whole-image; test seeds content-keyed base and asserts the rewrite (TS twin not checked) | yes: undo of paint renamed assets |
| add/remove layer asset | test | framework gives no-ops and refusals an empty inverse | expects that; leaf refusal still checked, applied-only sum law dropped for the rejected case | no |
| merge-layers | test | snapshots and inverses not retired | retired | no |
| merge testkit | harness | 2^20 lifetime fuel (cause inferred) | `HostLifetimeStock::FUEL`; per-turn grants unchanged | no |

Open: bake laws (2); merge-down cancellation needs 77 close turns against 64 (limit untouched); ephemeral lanes (suspect framework); mounted archive default selection (needs original caller loan, probably framework); refused file import never retires `importPngFile` and spends the whole copy budget (treat as production loop).

## Session config (11; not compiled)

| Test | Wrong part | Cause | What changed | Can a user notice it? |
| --- | --- | --- | --- | --- |
| 7 op-text round trips | CODE | `RasterConfigMutation::print_op` omitted the verb that `parse_op` required (✏️editor/🎚️config) | both use framework `variants_text::{parse_op, print_op}` | yes: stored settings could not be replayed |
| original_config_pack_restores_flat_coverage | framework (open) | receiving escrow drops 36 → 4 under one-item grant, never topped up (🧵️job/⏱️context/🛬️owned `original_receiving_outcome_body`) | nothing | unknown |
| large_selection_uses_its_construction_proof, malformed_late_rows | open | same assert, cause only inferred | nothing | unknown |
| completed_selection_contract_round_trips | framework (open) | record-schema close needs a Source turn (`close_dispatch`), fixture uses plain effect step | nothing | unknown |
| image-storage `every_entry_way_follows_the_shared_limits`, TS `the fixture's limits are the owning constants`, `raster_refused_file_import_leaves_no_layer_or_asset` | test (fixtures) | Rule changed: `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` in `📡️spr/🧵️channel/📦️archive/🧬️schema/🦀️.rs:3` is now `EDIT_MAXIMUM_BYTES + 16 MiB` (80 MiB, uncommitted change of 2026-12-23 15:17, author not found), so the raster image budget is 60 MiB, not 12 MiB | fixture.json limits and boundary rows rescaled (same cases, same outcomes); TS test reads the sum; over-budget PNG regenerated 1537x1537 -> 3073x3840 with Sharp (`make-over-budget-png.ts`). TS 4/4; Rust not run | Yes: a document now takes images up to 60 MiB of stored pixels |
| group 1a on r2: raster-mutations, raster-diff 15 and 9 passed; raster-model 7 passed, `populated_document_round_trip_and_reparse_refusal_retire_snapshots` failed | asset | demo `🗣️.dsl.semio` lacks empty `content {}` blocks in r2 | fixed live by content, arrives with the next sync | No |

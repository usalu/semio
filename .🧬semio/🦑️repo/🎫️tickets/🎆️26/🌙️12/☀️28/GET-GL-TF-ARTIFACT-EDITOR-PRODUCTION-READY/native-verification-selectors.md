# Native verification selectors

These are exact selectors for the actual `repo test-rust` CLI (`repo test rust` is interpreted as the generic `repo test` path surface). The CLI selects the smallest package and `--lib` or named integration target, applies exact libtest filters, and can batch multiple selectors in one request. They are instructions only: this inventory did not schedule or run any native build. Paths below were derived from the checked-in module mounts and have not yet been confirmed against a compiled `--list`; an unmatched selector is not a pass.

`cfg(test)` mounts the model intake, archive actor, range/root/canonical readers, editor retained work, JSON test primitives and snapshot tests automatically during their owning crate's library tests. The editor manifest already enables the model `testing` feature in its dev dependency; model's own test build has its declared `semio-framework-job` testkit dev dependency. No additional feature flag is required for these selectors as currently mounted. These tests do not activate the live reducer.

## ZIP codec

Owning package: `semio-framework-deflate`.

```sh
repo test-rust \
  semio_framework_deflate::zip_archive::tests::streamed_entries_match_independent_fixture_and_zip_oracle \
  semio_framework_deflate::zip_archive::tests::cancellation_releases_retained_history_before_terminal_drop \
  semio_framework_deflate::zip_archive::tests::streamed_entry_refuses_bad_crc_lengths_and_truncation \
  semio_framework_deflate::zip_archive::tests::streamed_entry_obeys_cancel_and_allocation_backpressure \
  semio_framework_deflate::zip_archive::tests::failing_inflate_turn_reports_all_bytes_it_touched \
  semio_framework_deflate::zip_archive::tests::directory_cursor_enumerates_independent_zip_under_single_byte_grants \
  semio_framework_deflate::zip_archive::tests::directory_cursor_refuses_limits_before_emitting_an_extra_entry \
  semio_framework_deflate::zip_archive::tests::directory_cursor_enforces_large_declared_count_before_scanning_headers \
  semio_framework_deflate::zip_archive::tests::directory_cursor_stops_on_cancel_source_change_and_invalid_utf8 \
  semio_framework_deflate::zip_archive::tests::synchronous_index_refuses_entry_count_before_parsing_headers \
  semio_framework_deflate::zip_archive::tests::stored_length_mismatch_is_refused_before_copying \
  semio_framework_deflate::zip_archive::tests::header_pass_defers_local_validation_until_range_admission \
  semio_framework_deflate::zip_archive::tests::deflated_zip_history_reservation_uses_original_funding_marker
```

## Model intake and package owner

Owning package: `semio-s-artifact-stdio-gltf-model`.

```sh
repo test-rust \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::tests::intake_enforces_envelope_path_and_local_order_with_one_ready_member \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::tests::package_wide_file_limit_is_preflighted_before_path_admission \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::tests::package_ledger_commits_only_verified_members_and_enforces_shared_limits \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::tests::paged_path_index_matches_neutral_keys_and_retires_original_pages \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::tests::package_collection_keeps_stable_original_pages_until_snapshot_handoff \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::tests::paged_path_scratch_rewinds_and_overwrites_across_original_pages \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::tests::member_owner_accepts_funded_multi_byte_spans_across_page_boundaries \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::tests::cancelling_preflight_pays_fixed_directory_frame_before_terminal
```

## Model source custody

Owning package: `semio-s-artifact-stdio-gltf-model`.

```sh
repo test-rust \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::stable_source::tests::original_exclusive_source_rejects_foreign_or_unfunded_access
```

## Model original archive actor

Owning package: `semio-s-artifact-stdio-gltf-model`.

```sh
repo test-rust \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::preflight::tests::original_archive_preflight_settles_validates_identity_and_closes \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::preflight::tests::cancelled_original_archive_preflight_retires_without_a_result \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::preflight::tests::archive_envelope_respects_prior_package_byte_custody \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::preflight::tests::cancelled_candidate_releases_paid_path_before_original_source \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::preflight::tests::actual_prior_collection_admits_new_candidate_and_retires \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::preflight::tests::actual_prior_collection_rejects_duplicate_before_local_header \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::preflight::tests::actual_deflated_candidate_validates_local_header \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::preflight::tests::actual_candidate_rejects_invalid_local_signature \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::preflight::tests::actual_stored_candidate_rejects_bad_crc \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::preflight::tests::actual_deflated_candidate_rejects_bad_crc \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::preflight::tests::actual_partial_member_cancels_and_retires \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::preflight::tests::actual_verified_handoff_cancels_without_ledger_commit \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::intake::preflight::tests::actual_archive_preserves_prior_index_and_quota_across_members
```

## Model root, range, and canonical member

Owning package: `semio-s-artifact-stdio-gltf-model`.

```sh
repo test-rust \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::root_policy::tests::paid_root_selection_matches_neutral_corpus_with_bounded_tie_comparisons \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::root_policy::tests::policy_rejects_out_of_order_candidates_and_inconsistent_compare_lengths \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::range_read::tests::member_ranges_lend_bounded_original_spans_and_cancel_cleanly \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::range_read::tests::glb_layout_reads_headers_through_the_original_package_pages \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::verified_member::tests::canonical_archive_stages_only_its_verified_member_output \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::verified_member::tests::cancelling_with_unverified_decoder_output_never_yields_a_snapshot \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::verified_member::tests::original_job_constructs_owned_archive_and_returns_its_backing \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::verified_member::tests::host_driver_quotes_each_action_and_returns_only_verified_or_cancelled_custody \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::verified_member::tests::verified_glb_archive_lends_its_original_json_and_optional_bin \
  semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::package::verified_member::tests::verified_json_member_exposes_original_pages_but_no_whole_slice
```

## Editor retained FileWork

Owning package: `semio-s-artifact-stdio-gltf-editor`.

```sh
repo test-rust \
  semio_s_artifact_stdio_gltf_editor::editor::gltf::component::retained_import::file_work::tests::archive_work_reports_real_progress_and_closes_before_its_original_source \
  semio_s_artifact_stdio_gltf_editor::editor::gltf::component::retained_import::file_work::tests::staged_direct_files_reach_typed_document_and_close_before_source \
  semio_s_artifact_stdio_gltf_editor::editor::gltf::component::retained_import::file_work::tests::cancellation_prefixes_retire_decoder_before_original_package \
  semio_s_artifact_stdio_gltf_editor::editor::gltf::component::retained_import::file_work::tests::direct_glb_reuses_original_storage_only_when_package_resolution_is_unneeded \
  semio_s_artifact_stdio_gltf_editor::editor::gltf::component::retained_import::file_work::tests::direct_json_resolves_two_inline_buffers_and_keeps_original_uris \
  semio_s_artifact_stdio_gltf_editor::editor::gltf::component::retained_import::stable_source::tests::only_the_released_wire_can_unlock_the_original_direct_vector \
  semio_s_artifact_stdio_gltf_editor::editor::gltf::component::retained_import::stable_source::tests::zip_vec_is_unchanged_on_denial_and_moves_once_into_the_original_source
```

## JSON grammar and paid lookahead

Owning package: `semio-framework-pack-json-core`.

```sh
repo test-rust \
  semio_framework_pack_json_core::parser_and_grammar_cursor::actual_work_tests::grammar_selected_utf8_probe_counts_actual_work_before_error \
  semio_framework_pack_json_core::parser_and_grammar_cursor::actual_work_tests::paid_lookahead::tests::paid_peek_denial_identity_and_cached_delimiter \
  semio_framework_pack_json_core::parser_and_grammar_cursor::actual_work_tests::paid_lookahead::tests::no_overdraft_can_observe_source_before_full_finite_work \
  semio_framework_pack_json_core::parser_and_grammar_cursor::actual_work_tests::paid_lookahead::tests::invalid_zero_work_quote_cannot_read_a_byte \
  semio_framework_pack_json_core::parser_and_grammar_cursor::string_run_tests::owned_ascii_string_turns_match_the_scalar_grammar_and_serde_json \
  semio_framework_pack_json_core::parser_and_grammar_cursor::string_run_tests::bounded_bulk_byte_turns_yield_without_changing_the_json_document \
  semio_framework_pack_json_core::borrowed_read_source::ascii_scan::tests::ascii_prefix_turns_pay_lookup_and_preserve_unfunded_state \
  semio_framework_pack_json_core::borrowed_read_source::ascii_scan::tests::fallback_lookup_is_quoted_before_access \
  semio_framework_pack_json_core::borrowed_read_source::ascii_scan::tests::overdraft_does_not_start_a_scan_without_ordinary_work
```

## Recursive snapshot and derive

Owning package: `semio-s-artifact-stdio-gltf-model-snapshot`.

```sh
repo test-rust \
  semio_s_artifact_stdio_gltf_model_snapshot::standards::v2_0::subsets::any::schema::snapshot::component::attribute_map_and_defaults::recursive_retirement_tests::recursive_gltf_attribute_owner_retires_nested_original_storage
```

## Generic recursive derive integration test

Owning package: `semio-framework-value-derive`.

```sh
repo test-rust \
  semio_framework_value_derive::cold_owner_quote::recursive_self_fields_retire_through_the_generated_cursor
```
## Deliberately ignored desired-contract regressions

These two tests are `#[ignore]` because the current generic JSON grammar still reads before it pays source work. `repo test-rust` considers an ignored test a decided result and does not expose a libtest `--ignored` flag; an ignored result is not verification. After implementing the framework fix, remove the ignore attributes and use these exact selectors with `repo test-rust`. For an intentional pre-fix failure demonstration, the sanctioned Cargo ingress can run each one with `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-pack-json-core --lib -- <filter-without-crate-prefix> --exact --ignored`; expect the desired-contract assertion to fail until the fix lands.

```text
semio_framework_pack_json_core::parser_and_grammar_cursor::actual_work_tests::generic_source_demand_quotation_does_not_read_unfunded_bytes
semio_framework_pack_json_core::parser_and_grammar_cursor::actual_work_tests::generic_source_tiny_work_grant_does_not_read_unfunded_bytes
```

The archive actor, paged JSON boundary and paid lookahead tests remain staged and unverified until their actual owning crate reports passing native results. The release-era ZIP local/central-header consistency limitation and live archive typed-receive integration are separate open work.

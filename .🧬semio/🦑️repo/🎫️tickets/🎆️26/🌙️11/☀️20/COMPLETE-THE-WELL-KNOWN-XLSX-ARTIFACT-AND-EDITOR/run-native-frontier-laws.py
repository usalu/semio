import os
from pathlib import Path
import subprocess
import sys


def main():
    """🧪️ Runs the framework and workbook laws affected by mounted grant propagation."""
    ticket = Path(__file__).parent
    workspace = next(p for p in ticket.parents if (p / "🧰️framework").is_dir())
    generated = ticket / "🗑️generated"
    generated.mkdir(exist_ok=True)
    env = os.environ | {
        "CARGO_TARGET_DIR": str(generated / "cargo"),
        "CARGO_BUILD_JOBS": "1",
        "CARGO_INCREMENTAL": "0",
        "RUSTC": "rustc",
        "RUSTC_WRAPPER": "",
        "SEMIO_TEST_ARTIFACT_DIR": str(generated),
    }
    if os.environ.get("SEMIO_XLSX_LOCAL_BUILD_DIR"):
        private = generated / "native-private"
        env.update(CARGO_BUILD_BUILD_DIR=str(private / "b"), CARGO_TARGET_DIR=str(private / "t"),
                   CARGO_PROFILE_DEV_DEBUG="0", CARGO_PROFILE_TEST_DEBUG="0")
    modules = Path("🧰️framework/🔨️modules")
    store = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store")
    xlsx = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
    base = xlsx / "🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
    cases = (
        ("xml-wide-siblings", Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot"), ["--lib", "wide_xml_siblings_round_trip_and_release_under_a_fixed_grant"]),
        ("item-floor-receiving", modules / "🧵️job/⏱️context",
         ["--features", "testkit", "--test", "original-native-progress", "receiving_floor"]),
        ("ui-presented-blur", modules / "🖱️ui/🎯️targets/🧊️wgpu/⚡️events/🧪️tests/🥣️companion", ["--lib", "presented_input_blur_keeps_canonical_value_without_a_commit"]),
        ("ui-empty-presentation", modules / "🖱️ui/🎯️targets/🧊️wgpu/🖌️paint/🧪️tests/🥣️companion", ["--lib", "idle_input_presentation_keeps_explicit_empty_text"]),
        ("ui-events-all", modules / "🖱️ui/🎯️targets/🧊️wgpu/⚡️events/🧪️tests/🥣️companion", ["--lib"]),
        ("ui-typed-wire", modules / "🖱️ui/🧬️contract/🛡️limits", ["--lib", "typed_wire_neutral_component_defaults_match_serde"]),
        ("ui-resident-all", modules / "🖱️ui/🧬️contract/🧪️tests/🥣️companion", ["--lib", "resident"]),
        ("ui-root-reservation", modules / "🖱️ui/🧬️contract/🧪️conformance", ["--lib", "root_reservation"]),
        ("ui-refresh-all", modules / "🖱️ui/🧬️contract/🧪️conformance", ["--lib", "refresh::"]),
        ("ui-patch-all", modules / "🖱️ui/🧬️contract/🧪️conformance", ["--lib", "patch_pages"]),
        ("ui-patch-size", modules / "🖱️ui/🧬️contract/🧪️conformance", ["--lib", "instance_lifetime_ui_patch_storage_first_payload_does_not_reserve_logical_capacity"]),
        ("record-host-turn", modules / "🌱️value/🌳️tree/🟰️equal", ["--test", "record_host_turn"]),
        ("item-floor-equality", modules / "🌱️value/🌳️tree/🟰️equal", ["--test", "sequence_original"]),
        ("item-floor-structural", store / "📬️one-item-owners", ["--test", "mutation_apply", "paged_semantic_item_floor"]),
        ("item-floor-replay", store / "🔁️replay/🎮️operation", ["--test", "operation-unit", "replay_task_admits"]),
        ("item-floor-central-xlsx", base / "🧬️schema", ["--test", "central_diff_owner", "central_owner_replaces_one_cell_with_original_receipt"]),
        ("sparse-worksheet-calculation", xlsx, ["--test", "model_laws", "worksheet_window_validates"]),
        ("viewport-row-projection", xlsx, ["--test", "model_laws", "worksheet_window_skips_offscreen_row_cells_after_full_validation"]),
        ("viewport-identity", base, ["--test", "editor_laws", "duplicate_sheet_name_cannot_bind_grid_to_another_part"]),
        ("viewport-physical-owner", base / "🧬️schema/💡️inferences/🪟️viewport-index", ["--lib", "physical_first_coordinates_are_bounded_and_source_bound"]),
        ("viewport-physical-complete", base / "🧬️schema/💡️inferences/🪟️viewport-index", ["--lib"]),
        ("strict-mounted-profile", base.parent / "🔒️strict", ["--test", "mounted_profile_history"]),
        ("transitional-mounted-profile", base.parent / "🌉️transitional", ["--test", "mounted_profile_history"]),
        ("strict-current", base.parent / "🔒️strict", ["--lib"]),
        ("transitional-current", base.parent / "🌉️transitional", ["--lib"]),
        ("transitional-reopen", base.parent / "🌉️transitional", ["--lib", "natural_media_save_reopens_the_same_workbook", "--", "--test-threads=1"]),
        ("member-genesis-pages", store / "🧩️composition/🚪️open/🏭️operation", ["--lib", "large_genesis_preserves_bytes_under_bounded_page_grants"]),
        ("archive-stall-policy", store.parent / "🔌️plugin/🪜️maintenance-ladder", ["--lib", "archive_stall_policy_laws"]),
        ("native-mutation-batch-admission", store / "🧾️document", ["--lib", "batch_admission"]),
        ("dsl-pack-batch-equivalence", store.parent / "🗣️dsl", ["--lib", "tagged_pack_batches_match_single_steps_and_preserve_late_refusal"]),
        ("dsl-pack-conversion-quote", store.parent / "🗣️dsl", ["--lib", "conversion_quote_visits_each_fixture_node_under_bounded_work"]),
        ("paged-archive-command", store.parent / "📡️spr/🧵️channel", ["--test", "original-command-cursor", "--", "--test-threads=1"]),
        ("base-viewer", base, ["--lib", "viewer"]),
        ("base-dense-editable-grid", base, ["--lib", "dense_editable_grid", "--", "--nocapture"]),
        ("base-grid-revisions", base, ["--lib", "requested_grid_window_mints_exact_occupied_and_vacant_revisions"]),
        ("editor-shell", base, ["--test", "editor_laws", "shell_commands::", "--", "--test-threads=1"]),
        ("editor-shell-large-archive", base, ["--test", "editor_laws", "large_workbook_shell_archive", "--", "--test-threads=1", "--nocapture"]),
        ("editor-current", base, ["--test", "editor_laws", "--", "--test-threads=1"]),
        ("model-current", xlsx, ["--test", "model_laws", "--", "--test-threads=1"]),
        ("xlsx-conformance-fixture", xlsx, ["--test", "model_laws", "conformance_laws"]),
        ("worksheet-revision-batch", base / "🧬️schema/🗣️vocabulary", ["--test", "worksheet_overlay_laws"]),
        ("formula-information", base / "🧬️schema/🧮️calculation", ["--test", "calculation_laws"]),
        ("conditional-count", base / "🧬️schema/🧮️calculation", ["--test", "calculation_laws", "conditional_count"]),
        ("sumproduct", base / "🧬️schema/🧮️calculation", ["--test", "calculation_laws", "sumproduct"]),
        ("range-source", base, ["--test", "owned_revision_laws", "range_source_retries_and_derives_original_coordinates", "--", "--test-threads=1"]),
    ("range-expression", base / "✏️editor/🔢️numeric", ["--lib", "range_expression_laws"]),
        ("number-format-current", base, ["--test", "editor_laws", "number_format_projection"]),
        ("number-format-display", base, ["--test", "editor_laws", "standard_number_presentation_matches_libreoffice_fixture"]),
        ("custom-calendar-display", base, ["--test", "editor_laws", "custom_calendar_presentation_matches_libreoffice_fixture"]),
        ("edit-recalculation-scope", base, ["--test", "editor_laws", "recalculation_scope"]),
        ("grid-cell-fields", base, ["--lib", "shared_literal_grid_fields_read_the_original_text_once"]),
        ("worksheet-presentation", base, ["--test", "editor_laws", "presentation"]),
        ("number-format-window", base, ["--test", "editor_laws", "number_format_window"]),
        ("range-cache", base, ["--test", "range_cache_laws", "--", "--test-threads=1"]),
        ("owned-revision", base, ["--test", "owned_revision_laws", "owned_revision_", "--", "--test-threads=1"]),
        ("ordered-numeric", base, ["--test", "owned_revision_laws", "ordered_numeric_rows_match_reference_fixture_and_retire_partial_work", "--", "--test-threads=1"]),
        ("anchor-loan", base, ["--test", "anchor_loan_laws", "anchor_proof_loan_returns_the_original_source_after_cancellation", "--", "--test-threads=1"]),
        ("owned-worksheet", base, ["--test", "anchor_loan_laws", "owned_worksheet_returns_the_original_workbook_after_cancellation", "--", "--test-threads=1"]),
        ("owned-cells", base, ["--test", "owned_cells_laws", "owned_original_cells_classify_fixture_and_return_every_parent", "--", "--test-threads=1"]),
        ("formula-absence", base, ["--test", "anchor_loan_laws", "formula_absence_certificate_returns_original_owners_after_cancellation", "--", "--test-threads=1"]),
        ("formula-present", base, ["--test", "owned_cells_laws", "formula_presence_rejects_absence_and_returns_original_owners", "--", "--test-threads=1"]),
        ("workbook-discovery", base / "✏️editor/📚️workbook-source", ["--lib", "workbook_cursor_resumes_in_neutral_sheet_order"]),
        ("worksheet-discovery", base / "✏️editor/🧮️workbook-formulas", ["--lib", "worksheet_cursor_resolves_neutral_sheet_order"]),
        ("mounted-reopen", base, ["--test", "mounted_store", "reopen", "--", "--test-threads=1"]),
        ("worksheet-clear", base / "🧬️schema/🔺️diff/🪡️worksheet-cells", ["--lib", "clear_test::"]),
        ("clipboard-current", xlsx, ["--test", "clipboard_laws"]),
        ("base-io-current", xlsx, ["--test", "base_io_laws"]),
        ("xlsx-codec-paged", xlsx, ["--test", "sqlite_laws", "--", "--test-threads=1"]),
        ("base-model-current", xlsx, ["--test", "model_laws"]),
        ("formula-cache-current", xlsx, ["--test", "formula_cache_laws"]),
        ("canonical-save-current", base, ["--test", "canonical_save_laws"]),
        ("batch-mutation-laws", base, ["--test", "mutation_laws", "--", "--test-threads=1"]),
        ("shared-restore-wire", base, ["--test", "formula_mutation_laws", "shared_formula_restore_wire"]),
        ("formula-mutation-current", base, ["--test", "formula_mutation_laws"]),
        ("sheet-array-undo", base, ["--test", "formula_mutation_laws", "typed_sheet_changes", "--", "--nocapture"]),
        ("xlsx-mutation-oracle", xlsx / "🔮️oracles", ["--lib"]),
        ("batch-numeric-journal", base / "🧬️schema/🔺️diff/🪡️numeric-batch", ["--test", "original_numeric_journal", "--", "--test-threads=1"]),
        ("batch-numeric-receipt", base / "🧬️schema/🔺️diff/🪡️numeric-batch", ["--test", "original_numeric_receipt", "action_receipt_requires", "--", "--test-threads=1"]),
        ("batch-numeric-lexeme", base / "🧬️schema/🔺️diff/🪡️numeric-batch", ["--test", "original_numeric_lexeme", "original_mutation_diff_lexemes", "--", "--test-threads=1"]),
        ("batch-numeric-sparse-text", base / "🧬️schema/🔺️diff/🪡️numeric-batch/🎯️semantic", ["--test", "original_numeric_coordinate", "original_sparse_numeric_patch", "--", "--test-threads=1"]),
        ("batch-numeric-values", base / "🧬️schema/🔺️diff/🪡️numeric-batch/🎯️semantic", ["--test", "original_numeric_coordinate", "original_numeric_values", "--", "--test-threads=1"]),
        ("batch-numeric-worksheet-match", base / "🧬️schema/🔺️diff/🪡️numeric-batch/🎯️semantic", ["--test", "original_numeric_coordinate", "original_worksheet_match_qualifies", "--", "--test-threads=1"]),
        ("batch-numeric-coordinate", base / "🧬️schema/🔺️diff/🪡️numeric-batch/🎯️semantic", ["--test", "original_numeric_coordinate", "original_coordinate_selects", "--", "--test-threads=1"]),
        ("viewport-address-current", base, ["--test", "mutation_laws", "viewport_revisions"]),
        ("structural-revision-overlay", base / "🧬️schema/🗣️vocabulary", ["--test", "worksheet_overlay_laws", "--", "--nocapture"]),
        ("structural-revision-cursors", base / "🧬️schema/💡️inferences", ["--test", "worksheet_cursor_laws"]),
        ("structural-revision-retained", base / "🧬️schema/🧬️mutations", ["--test", "retained_replacement_native"]),

        ("mounted-archive-array", base, ["--test", "mounted_store", "mounted_array_edit_requests_calculation_and_reopens", "--", "--nocapture"]),
        ("mounted-sumproduct", base, ["--test", "mounted_store", "mounted_sumproduct"]),
        ("mounted-cancel-array", base, ["--test", "mounted_store", "registered_array_cancel", "--", "--test-threads=1"]),
        ("mounted-dense-cut", base, ["--test", "mounted_store", "mounted_dense_cut", "--", "--test-threads=1"]),
        ("mounted-paste-workload", base, ["--test", "mounted_store", "mounted_paste_workload", "--", "--test-threads=1"]),
        ("mounted-current", base, ["--test", "mounted_store", "--", "--test-threads=1"]),
        ("mounted-expanded-paste", base, ["--test", "mounted_store", "expanded_numeric_cells", "--", "--test-threads=1", "--nocapture"]),
        ("mounted-clipboard-capacity", base, ["--test", "mounted_store", "at_clipboard_capacity", "--", "--test-threads=1", "--nocapture"]),
        ("mounted-literal-paste", base, ["--test", "mounted_store", "mounted_paste_replaces_shared_text", "--", "--nocapture"]),
        ("mounted-numeric-publication", base, ["--test", "mounted_store", "mounted_numeric_batch"]),
        ("mounted-dense-cut", base, ["--test", "mounted_store", "mounted_dense_cut", "--", "--test-threads=1", "--nocapture"]),
        ("mounted-formula-paste", base, ["--test", "mounted_store", "mounted_formula_paste_batches", "--", "--test-threads=1", "--nocapture"]),
        ("mutation-work-inverse", modules / "📡️replication/🎮️mutation/🧳️retained", ["--test", "original-work-grant"]),
    )
    case_index = {name: (project, arguments) for name, project, arguments in cases}
    selected = dict.fromkeys(sys.argv[1:]) or case_index
    if selected.keys() - case_index.keys():
        raise SystemExit("Unknown test selection")
    failed = False
    for name in selected:
        project, arguments = case_index[name]
        variant = os.environ.get("SEMIO_XLSX_TEST_LOG_TAG", "")
        log = generated / f"{name}{('-' + variant) if variant else ''}.log"
        manifest = project / "📦️packages/🦀️rust/Cargo.toml"
        with log.open("w") as stream:
            result = subprocess.run(
                ["cargo", "test", "--locked", "--manifest-path", str(manifest), *arguments],
                cwd=workspace, env=env, stdout=stream, stderr=subprocess.STDOUT,
            )
        with log.open(errors="replace") as stream:
            checks = [line.rstrip() for line in stream if line.startswith(("error", "test result:"))]
        print(f"{name} exit={result.returncode}", *checks[-8:], sep="\n", flush=True)
        failed |= result.returncode != 0 or not any("test result: ok. " in line and "ok. 0 passed" not in line for line in checks)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())

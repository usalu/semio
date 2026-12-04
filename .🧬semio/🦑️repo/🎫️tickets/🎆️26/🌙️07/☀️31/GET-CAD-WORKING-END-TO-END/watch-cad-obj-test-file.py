"""🧪️ Verify a public native CAD suite through its normal managed Rust route."""
import argparse
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
import time

sys.dont_write_bytecode = True

from watch_priority_owners import alive, parse_watch_args

paid = runpy.run_path(str(Path(__file__).with_name("watch-paid-root-recovery.py")))
CAD, classify = paid["CAD"], paid["classify"]

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
OUTPUT = TICKET / "🗑️generated"
TARGET = "🧰️framework/🔨️modules/🏗️mesh-engine/🧪️tests/🔬️obj/🦀️.rs"
HISTORY = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧩️suites/⏪️history-convergence/🦀️.rs"
IMPORT_MEDIA = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧩️suites/📥️import-media/🦀️.rs"
HISTORY_LAWS = (
    "context::documents_reload_identically",
    "context::child_history_edits_end_to_end",
    "context::quick::history_edits_end_to_end",
    "context::quick::conflict_history_edits_end_to_end",
    "history_and_convergence::two_instances_converge_disjoint_edits_via_backbone",
)
IMPORT_MEDIA_LAWS = (
    "geometry_media_and_owners::cad_imported_geometry_batches_preserve_exact_typed_owners_and_controlled_close",
    "geometry_media_and_owners::cad_imported_geometry_model_operation_wire_preserves_original_forward_inverse",
    "geometry_media_and_owners::cad_imported_geometry_parent_operation_pack_keeps_exact_forward_inverse_owners",
    "geometry_media_and_owners::cad_intrinsic_geometry_media_preserves_actual_file_owner",
    "geometry_media_and_owners::cad_media_pricing_retains_exact_source_through_progress_cancel_and_refusal",
    "geometry_media_and_owners::cad_owned_geometry_media_settles_renders_and_undo_redoes_atomically",
    "load_budget::the_demo_document_loads_within_its_record_budget",
    "load_budget::cancelling_the_demo_load_preserves_the_document_and_allows_reload",
)
IMPORT_PROGRESS = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧩️suites/📥️import-progress/🦀️.rs"
IMPORT_PROGRESS_REGRESSIONS = (
    "import_and_progress::world_windows_show_localized_progress_and_cancel_only_for_their_own_operations",
    "import_and_progress::valid_obj_and_step_files_import_into_the_shape_pane_through_the_mounted_command",
)
ENGAGEMENT = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧩️suites/🪢️commands-engagement/🦀️.rs"
ENGAGEMENT_LAWS = (
    "engagement_and_import::engagement_starts_box_interaction_session",
    "engagement_and_import::world_pointer_move_updates_live_preview_without_committing_or_emitting_mutations",
    "engagement_and_import::every_engagement_step_is_window_transient_state_never_config",
    "engagement_and_import::engagement_repeat_last_restarts_the_last_finalized_interaction",
    "engagement_and_import::import_spatial_modelspace_round_trips",
    "engagement_and_import::import_cad_file_action_accepts_spatial_json_text_string_payload",
    "engagement_and_import::import_cad_file_action_imports_obj_by_extension",
    "engagement_commit_and_render_probes::empty_submit_during_a_session_fires_the_state_confirm_and_commits",
    "engagement_commit_and_render_probes::engagement_steps_are_window_state_until_the_one_committing_edit",
    "engagement_commit_and_render_probes::cad_interaction_scope_keeps_hover_to_the_world_bodies",
    "engagement_commit_and_render_probes::world_scene_render_cost_probe",
    "engagement_commit_and_render_probes::current_pane_exports_its_real_solids",
)
PAID_LAWS = (
    "command_fixtures_and_retained_lanes::every_example_load_is_admitted_and_settles_through_the_host_document_archive_door",
    "command_fixtures_and_retained_lanes::retained_cad_presence_close_empty_lanes_have_exact_owners",
    "command_fixtures_and_retained_lanes::retained_factory_proofs_activate_the_real_cad_manifest_and_close_under_the_production_grant",
    "command_fixtures_and_retained_lanes::translate_across_two_panes_qualifies_every_touched_child",
)
SCOPES = {
    "obj": (TARGET, "OBJ", 3, ()),
    "paid": (CAD, "paid CAD", 15, PAID_LAWS),
    "history": (HISTORY, "CAD History", 16, HISTORY_LAWS),
    "import-media": (IMPORT_MEDIA, "CAD import media", len(IMPORT_MEDIA_LAWS), IMPORT_MEDIA_LAWS),
    "import-progress": (IMPORT_PROGRESS, "CAD import progress", 22, IMPORT_PROGRESS_REGRESSIONS),
    "engagement": (ENGAGEMENT, "CAD engagement", len(ENGAGEMENT_LAWS), ENGAGEMENT_LAWS),
}


def wait_native_backing(deadline, report):
    """💽️ Waits for Repo’s physical compiler backing before a fresh source capture."""
    native = runpy.run_path(str(TICKET / "run-cad-child-history-owned.py"))
    backing = None
    waiting = False
    while time.monotonic() < deadline:
        try:
            if backing is None:
                backing = native["native_storage_backing"]()
            deficit = native["native_storage_deficit"](backing)
            if deficit == 0:
                return True
            if not waiting:
                report(f"Waiting for native compiler storage at {backing}, {deficit} bytes below its declared critical watermark")
                waiting = True
        except (OSError, ValueError, TypeError, KeyError, subprocess.SubprocessError):
            backing = None
        time.sleep(5)
    return False


def target_for_scope(scope):
    """🎯 Resolve one authored native file selection."""
    return SCOPES[scope][0]


def exact_result(scope, value, output):
    """🧾️ Accept one local, executed and source-bound native file result."""
    rows = value.get("files", [])
    snapshots = re.findall(r"^Result is bound to source snapshot sha256:[a-f0-9]{12,64} \(root\)\.$", output, re.MULTILINE)
    if value.get("status") != "passed" or len(rows) != 1 or len(snapshots) != 1:
        return False
    row = rows[0]
    _, _, minimum, laws = SCOPES[scope]
    if laws:
        verdicts = re.findall(r"^test (\S+) \.\.\. (?:\[[^\n]*\n)*ok$", output, re.MULTILINE)
        if any(verdicts.count(law) != 1 for law in laws):
            return False
    return (row.get("file") == target_for_scope(scope) and not row.get("ranOn")
            and classify(row) == "passed" and row["pass"] >= minimum)


def main():
    selector = argparse.ArgumentParser(add_help=False)
    selector.add_argument("--scope", choices=SCOPES, default="obj")
    selected, remaining = selector.parse_known_args()
    args = parse_watch_args(remaining)
    scope = selected.scope
    label = SCOPES[scope][1]
    base = OUTPUT / f"cad-{scope}-test-file-{args.label}"
    with base.with_suffix(".log").open("x", encoding="utf-8", buffering=1) as log:
        print(f"Owner PID {os.getpid()}; awaiting {args.wait_pid}", file=log)
        deadline = time.monotonic() + 28800
        while any(alive(pid) for pid in args.wait_pid):
            if time.monotonic() >= deadline:
                return 124
            time.sleep(5)
        if any(os.environ.get(key) for key in ("SEMIO_SOURCE_SNAPSHOT", "SEMIO_SCRIPT_PROCESS_INVOCATION")):
            print(f"The managed {label} run requires its own frozen source invocation.", file=log)
            return 2
        if not wait_native_backing(deadline, lambda line: print(line, file=log, flush=True)):
            print("Native compiler backing did not meet its critical watermark before the dispatch deadline.", file=log)
            return 124
        env = {**os.environ, "SEMIO_SOURCE_SNAPSHOT_MODE": "on", "SEMIO_SOURCE_SNAPSHOT_FRESH": "1",
               "SEMIO_TEST_FILE_OFFLOAD": "never"}
        stdout, stderr = base.with_suffix(".json"), base.with_suffix(".stderr.log")
        with stdout.open("x", encoding="utf-8") as out, stderr.open("x", encoding="utf-8") as err:
            result = subprocess.run(["repo", "test-file", "--lang=en", "--json", "--", target_for_scope(scope)],
                                    cwd=ROOT, env=env, stdout=out, stderr=err, timeout=21600)
        if result.returncode:
            print(f"Managed {label} exit {result.returncode}", file=log)
            return result.returncode
        value = json.loads(stdout.read_text(encoding="utf-8"))
        passed = exact_result(scope, value, stderr.read_text(encoding="utf-8", errors="replace"))
        print(f"Managed {label} PASS" if passed else f"Managed {label} source-bound execution unverified", file=log)
        return 0 if passed else 2


if __name__ == "__main__":
    raise SystemExit(main())

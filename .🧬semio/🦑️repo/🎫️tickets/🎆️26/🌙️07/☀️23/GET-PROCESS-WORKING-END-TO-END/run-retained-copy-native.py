#!/usr/bin/env python3
"""🧪️ Runs exact native clipboard laws and exports the mounted Process archive fixtures."""

import argparse
from collections import Counter
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import time

from native_libtest_output import passed_libtest_names

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
GENERATED = TICKET / "🗑️generated"
VIEWER = "semio-s-artifact-process-process3d-viewer"
VIEWER_LAWS = (
    "create_process3d_viewer_builds_a_definition_for_the_viewer_role",
    "viewer_dialect_matches_the_artifact_coordinate",
    "viewer_copy_emits_the_complete_ordered_timeline",
    "viewer_copy_matches_independent_compact_wire_fixture",
    "definition_declares_the_world3d_surface_and_body_key",
    "render_world_scene_contains_processed_mesh",
    "the_default_layout_references_the_workpiece_window",
    "copy_work_is_send_with_typed_pending_owner",
    "viewer_host_events_preserve_document_and_history",
    "viewer_borrowed_clipboard_matches_independent_wire_fixture",
    "viewer_borrowed_clipboard_preserves_all_wire_variants",
    "viewer_retained_copy_encoder_matches_fixture_and_closes",
    "viewer_retained_copy_encoder_rejects_changed_sequence",
    "viewer_retained_copy_work_closes_unpublished",
    "viewer_retained_copy_publishes_the_original_timeline",
    "viewer_retained_copy_cancel_targets_the_original_operation",
    "viewer_retained_copy_empty_timeline_refuses_without_clipboard_write",
    "viewer_retained_copy_encoder_enforces_exact_utf8_limit",
    "viewer_retained_copy_large_valid_timeline_refuses_without_clipboard_write",
    "viewer_retained_copy_publishes_large_valid_timeline",
    "original_copy_cancellation_retires_encoded_and_unpublished_states",
)
STAGING_LAWS = (
    "original_clipboard_emission_preserves_custody_and_retires",
    "original_clipboard_metadata_construction_and_cancellation",
    "original_clipboard_effect_stage_preserves_custody",
    "original_clipboard_fault_stage_preserves_refusal_and_close",
)
WIT_FILTER = "clipboard_wit_payload_preserves_fragment"
HOST_FILTER = "clipboard_pack_fixture_is_exact_and_rejects_invalid_wire"
DEADLINE_FILTER = "ready_never_escapes_an_unfinished_native_construction_receipt"
LANES = (
    ("viewer", (VIEWER,), None, VIEWER_LAWS),
    ("staging", ("semio-plugin-surface-fixture",), "original_clipboard_", STAGING_LAWS),
    ("wire", ("semio-plugin-reactor-wit-bridge",), WIT_FILTER,
        (WIT_FILTER, f"{WIT_FILTER}_by_moving_owned_text")),
    ("deadline", ("semio-framework-job",), DEADLINE_FILTER, (DEADLINE_FILTER,)),
    ("native-host", ("semio-plugin-host-wit", "semio-plugin-host-imports"), HOST_FILTER, (HOST_FILTER, HOST_FILTER)),
)


def require_live_process(pid):
    if os.name == "nt":
        output = subprocess.check_output(["tasklist", "/FI", f"PID eq {pid}", "/FO", "CSV", "/NH"], text=True)
        if not any(len(row) > 1 and row[1] == str(pid) for row in csv.reader(output.splitlines())):
            raise ProcessLookupError(f"Native controller {pid} exited without a receipt")
    else:
        os.kill(pid, 0)


def wait_for_native(prerequisites):
    deadline = time.monotonic() + 28800
    for tag in prerequisites:
        receipt = GENERATED / f"{tag}.status"
        pid = int((GENERATED / f"{tag}.claim").read_text())
        while not receipt.is_file() or receipt.stat().st_size == 0:
            time.sleep(10)
            if time.monotonic() >= deadline:
                raise TimeoutError(f"Native prerequisite {tag} has no terminal receipt")
            if not receipt.is_file():
                require_live_process(pid)


def missing_laws(output, expected):
    passed = Counter(name.rsplit("::", 1)[-1] for name in passed_libtest_names(output))
    return [case for case in sorted(set(expected)) if passed[case] != expected.count(case)]


def viewer_suites(output):
    return re.findall(r"(?m)^test result: (\w+)\. (\d+) passed; (\d+) failed;", output)


def valid_viewer_suites(output):
    return sorted(viewer_suites(output)) == [("ok", "19", "0"), ("ok", "2", "0")]


def archive_pairs_exist(work):
    return all((work / "archives" / f"process-copy-{count}.{suffix}").is_file() and (work / "archives" / f"process-copy-{count}.{suffix}").stat().st_size > 0 for count in (200, 250) for suffix in ("semio-archive", "json"))


def check_existing_viewer(work, *, require_coherent=False):
    if (work / "status").read_text().strip() != "complete status=0":
        raise ValueError(f"{work.name} did not complete successfully")
    result = json.loads((work / "viewer.json").read_text())
    if result["exit"] != 0 or result["missing"] or result.get("archivePreflightExit") != 0:
        raise ValueError(f"{work.name} did not pass the recorded Viewer laws and archive preflight")
    output = (work / "viewer.log").read_text(errors="replace")
    missing = missing_laws(output, VIEWER_LAWS)
    roots = re.findall(r"(?m)^Result is bound to source snapshot sha256:([a-f0-9]{12,64}) \(root\)\.[ \t]*$", output)
    suites = viewer_suites(output)
    if missing or len(roots) != 1 or not valid_viewer_suites(output) or not archive_pairs_exist(work):
        raise ValueError(f"{work.name} has an incomplete Viewer verdict. Missing named laws {missing}, source receipts {len(roots)}, suites {len(suites)}")
    captured = re.findall(r"(?m)^Source snapshot sha256:([a-f0-9]{12,64}): [0-9]+ files\b", output)
    capture_events = re.findall(r"(?m)^Source snapshot sha256:", output)
    coherent = captured == roots and len(capture_events) == 1
    if require_coherent and not coherent:
        raise ValueError(f"{work.name} does not prove a coherent capture for its completed source")
    return {"passed": True, "source": roots[0], "laws": list(VIEWER_LAWS), "coherentCapture": coherent}


def run_native(lane, work, env, source_tag=None):
    name, packages, test_filter, expected = lane
    arguments = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test", "--locked"]
    if source_tag is not None:
        source = json.loads((GENERATED / f"acceptance-source-{source_tag}.json").read_text())
        manifest = Path(source["snapshotRoot"]) / "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.toml"
        arguments.extend(("--manifest-path", str(manifest)))
    for package in packages:
        arguments.extend(("-p", package))
    arguments.append("--lib")
    if name == "viewer":
        arguments.extend(("--test", "mounted-copy-archive"))
    if test_filter:
        arguments.append(test_filter)
    arguments.extend(("--", "--nocapture"))
    if source_tag is not None:
        arguments = ["repo", "capacity", "run", "--memory=1024", "--cpu=1", "--", "repo", "tools", "exec", "--light", "bun", "--", str(TICKET / "run-held-viewer-snapshot.ts"), source_tag, str(work / "held-source.json"), *arguments[2:]]
    log_path = work / f"{name}.log"
    with log_path.open("xb") as log:
        result = subprocess.run(arguments, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT)
    log_text = log_path.read_text(errors="replace")
    receipt = {"exit": result.returncode, "missing": missing_laws(log_text, expected), "log": log_path.name}
    if name == "viewer":
        receipt["suitesComplete"] = valid_viewer_suites(log_text)
    if source_tag is not None:
        try:
            proof = json.loads((work / "held-source.json").read_text())
            valid = (proof.get("version") == 1 and proof.get("digest") == source["digest"] and
                     proof.get("sourceRoot") == source["snapshotRoot"] and proof.get("holderPid") == source["holderPid"] and
                     proof.get("verdict") == "valid" and proof.get("exit") == 0 and
                     isinstance(proof.get("runRoot"), str) and proof["runRoot"] != source["snapshotRoot"])
        except (OSError, ValueError, KeyError, TypeError):
            valid = False
        receipt["heldSourceValid"] = valid
        if not valid:
            receipt["exit"] = 1
    return receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tag")
    parser.add_argument("prerequisites", nargs="*")
    parser.add_argument("--plan", action="store_true")
    parser.add_argument("--lane", choices=tuple(lane[0] for lane in LANES))
    parser.add_argument("--check-viewer", action="store_true")
    parser.add_argument("--require-coherent", action="store_true")
    parser.add_argument("--held-source", metavar="TAG")
    args = parser.parse_args()
    if not all(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]{0,40}", tag) for tag in [args.tag, *args.prerequisites]):
        parser.error("Invalid run tag")
    if args.held_source and (not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,40}", args.held_source) or args.lane != "viewer" or args.check_viewer):
        parser.error("--held-source requires a portable source tag and --lane viewer")
    if args.check_viewer:
        if args.prerequisites or args.plan or args.lane is not None:
            parser.error("--check-viewer evaluates one completed Viewer run")
        print(json.dumps(check_existing_viewer(GENERATED / args.tag, require_coherent=args.require_coherent)))
        return
    if args.require_coherent:
        parser.error("--require-coherent needs --check-viewer")
    lanes = tuple(lane for lane in LANES if args.lane is None or lane[0] == args.lane)
    if args.plan:
        print(json.dumps({"prerequisites": args.prerequisites, "lanes": lanes, "heldSource": args.held_source}))
        return
    work = GENERATED / args.tag
    work.mkdir()
    archives = work / "archives"
    archives.mkdir()
    env = os.environ | {"SEMIO_LANGUAGE": "en", "SEMIO_PROCESS_COPY_ARCHIVE_FIXTURES_DIR": str(archives)}
    phase, status = "waiting-for-native", 1
    try:
        wait_for_native(args.prerequisites)
        failed = False
        for lane in lanes:
            phase = lane[0]
            result = run_native(lane, work, env, args.held_source)
            if phase == "viewer" and not (result["exit"] or result["missing"]) and result["suitesComplete"] and archive_pairs_exist(work):
                stage = subprocess.run(["repo", "tools", "exec", "--light", "python3", "--",
                    str(TICKET / "run-viewer-copy-size-acceptance.py"), str(archives), "--preflight-only"],
                    cwd=ROOT, env=env | {"V": f"{args.tag}-size"}, capture_output=True, text=True)
                (work / "archive-preflight.log").write_text(stage.stdout + stage.stderr, encoding="utf-8")
                result["archivePreflightExit"] = stage.returncode
            if phase == "viewer" and "archivePreflightExit" not in result:
                result["archivePreflightExit"] = 1
            failed |= bool(result["exit"] or result["missing"] or result.get("archivePreflightExit", 0))
            (work / f"{phase}.json").write_text(json.dumps(result) + "\n", encoding="utf-8")
        phase, status = "complete", int(failed)
    finally:
        (work / "status").write_text(f"{phase} status={status}\n", encoding="utf-8")
    raise SystemExit(status)


if __name__ == "__main__":
    main()

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import time


COMMAND = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test", "--locked"]
GROUPS = {
    "editor": ["-p", "semio-s-artifact-process-process3d-editor", "--test", "process3d_history_archive_door", "--test", "process3d_workpiece_window"],
    "job": ["-p", "semio-framework-job", "--lib"],
}
REQUIRED = {
    "editor": {
        "a_document_with_checkpoints_alternatives_edits_and_reverts_exports_and_restores_identically",
        "an_editor_holding_its_polled_snapshot_read_closes_without_stalling",
        "importing_history_while_the_predecessor_closes_does_not_stall",
        "render_world_scene_replays_the_timber_beam_instead_of_the_fallback_box",
        "renderer_camera_gesture_republishes_the_pose_without_resetting_the_field_of_view",
    },
    "job": {"a_quote_without_depth_is_refused_as_the_callers_defect_not_as_a_ceiling",
            "ready_never_escapes_an_unfinished_native_construction_receipt"},
}


def receipt(group, output, exit_code):
    sources = re.findall(r"(?im)source snapshot sha256:([a-f0-9]{12,64})", output)
    names = set(re.findall(r"(?m)^test (?:[\w]+::)*(\w+) \.\.\. ok[ \t]*$", output))
    suites = [int(count) for count in re.findall(r"(?m)^test result: ok\.\s+(\d+) passed;\s+0 failed;", output)]
    valid = (exit_code == 0 and bool(sources) and len(suites) == (2 if group == "editor" else 1)
             and all(suites) and REQUIRED[group].issubset(names))
    return {"exit": exit_code, "source": sources[-1] if sources else None, "suiteCounts": suites,
            "missingRequired": sorted(REQUIRED[group] - names), "verified": bool(valid)}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("after", type=Path)
    parser.add_argument("work", type=Path)
    args = parser.parse_args()
    args.work.mkdir()
    (args.work / "owner.pid").write_text(f"{os.getpid()}\n")
    while not args.after.is_file() or not args.after.stat().st_size:
        time.sleep(20)
    phase, result = "waiting-for-mesh", 1
    try:
        failed = False
        for phase, selection in GROUPS.items():
            log = args.work / f"{phase}.log"
            with log.open("x") as output:
                code = subprocess.run([*COMMAND, *selection, "--", "--nocapture"], stdout=output, stderr=subprocess.STDOUT).returncode
            verdict = receipt(phase, log.read_text(errors="replace"), code)
            (args.work / f"{phase}.json").write_text(json.dumps(verdict) + "\n")
            failed |= not verdict["verified"]
        phase, result = "complete", int(failed)
    finally:
        (args.work / "status").write_text(f"{phase} status={result}\n")
    raise SystemExit(result)


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""🔁️ Rerun exactly the three native acceptance laws interrupted by scheduler loss."""
import json
import os
import subprocess
import sys
from pathlib import Path


TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
EDITOR = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/Cargo.toml"
METAL = "✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/Cargo.toml"
EDITOR_PACKAGE = "semio-s-artifact-process-process3d-editor"
CASES = (
    ("history-capability", EDITOR, EDITOR_PACKAGE, "--test", "process3d_interaction_behavior", "history_capability_selection_keeps_the_installed_machine_pair"),
    ("centered-mesh", EDITOR, EDITOR_PACKAGE, "--test", "process3d_workpiece_mesh_import", "small_centered_mesh_stock_saw_preview"),
    ("metal", METAL, "semio-s-plugin-process-metal", "--lib"),
)


def run_case(work, environment, case):
    key, manifest, package, *target = case
    command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test", "--locked", "--manifest-path", manifest, "-p", package, *target, "--", "--nocapture"]
    for attempt in range(1, 4):
        log = work / (f"{key}.log" if attempt == 1 else f"{key}.attempt-{attempt}.log")
        print(f"Starting {key} attempt {attempt}", flush=True)
        with log.open("x") as output:
            result = subprocess.run(command, cwd=ROOT, env=environment, stdout=output, stderr=subprocess.STDOUT)
        if not result.returncode or not did_not_start(log):
            return result.returncode
    return result.returncode


def did_not_start(log):
    with log.open(errors="replace") as output:
        return any("The required source snapshot could not be taken (Consistent fresh source snapshot required); the command did not start." in line for line in output)


def main():
    directory = "native-runner-loss-recovery-2026-12-04"
    cases = CASES
    if sys.argv[1:] == ["graph-recheck"]:
        directory += "-graph-recheck"
        cases = CASES[:2]
    elif sys.argv[1:]:
        raise SystemExit("Expected no arguments or graph-recheck")
    work = TICKET / "🗑️generated" / directory
    work.mkdir()
    (work / "owner.pid").write_text(f"{os.getpid()}\n")
    environment = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_SOURCE_SNAPSHOT_MODE": "on", "SEMIO_SOURCE_SNAPSHOT_FRESH": "1"}
    outcomes = {}
    for case in cases:
        key = case[0]
        code = run_case(work, environment, case)
        outcomes[key] = code
        with (work / f"{key}.status").open("x") as marker:
            marker.write(f"{code}\n")
        print(f"{key} exited {code}", flush=True)
    (work / "outcomes.json").write_text(json.dumps(outcomes) + "\n")
    return int(any(outcomes.values()))


if __name__ == "__main__":
    sys.exit(main())

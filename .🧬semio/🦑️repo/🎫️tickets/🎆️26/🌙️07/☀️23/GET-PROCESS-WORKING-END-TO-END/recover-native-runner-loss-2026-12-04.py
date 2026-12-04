#!/usr/bin/env python3
"""🔁️ Rerun exactly the three native acceptance laws interrupted by scheduler loss."""
import argparse
import json
import re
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


def command_for(case):
    key, manifest, package, *target = case
    return ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test", "--locked", "--manifest-path", manifest, "-p", package, *target, "--", "--nocapture"]


def valid_witness(case, exit_code, output):
    passing = re.findall(r"(?m)^test (\S+) \.\.\. ok[ \t]*$", output)
    summaries = re.findall(r"(?m)^test result: ok\. (\d+) passed; 0 failed;[^\n]*$", output)
    failures = re.search(r"(?m)^(?:test result: FAILED\.|test \S+ \.\.\. FAILED)", output)
    if exit_code or failures or len(summaries) != 1 or not passing or int(summaries[0]) != len(passing):
        return False
    if case[0] == "metal":
        return True
    return len(passing) == 1 and (passing[0] == case[-1] or passing[0].endswith("::" + case[-1]))


def run_case(work, environment, case):
    key = case[0]
    for attempt in range(1, 4):
        log = work / (f"{key}.log" if attempt == 1 else f"{key}.attempt-{attempt}.log")
        print(f"Starting {key} attempt {attempt}", flush=True)
        with log.open("x") as output:
            result = subprocess.run(command_for(case), cwd=ROOT, env=environment, stdout=output, stderr=subprocess.STDOUT)
        if result.returncode and did_not_start(log) and attempt < 3:
            continue
        if result.returncode:
            return result.returncode
        if not valid_witness(case, result.returncode, log.read_text(errors="replace")):
            print(f"{key} did not provide the required passing test witness", flush=True)
            return 1
        return 0


def did_not_start(log):
    with log.open(errors="replace") as output:
        return any("The required source snapshot could not be taken (Consistent fresh source snapshot required); the command did not start." in line for line in output)


def selection(arguments):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", nargs="?", choices=["graph-recheck"])
    parser.add_argument("--tag")
    parser.add_argument("--case", action="append", choices=[case[0] for case in CASES])
    args = parser.parse_args(arguments)
    if args.tag and not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,80}", args.tag):
        parser.error("Tag must contain only lowercase letters, digits and hyphens")
    if args.case and (not args.tag or len(args.case) != len(set(args.case))):
        parser.error("Case selection requires a tag and must not contain duplicates")
    if args.mode and args.case:
        parser.error("graph-recheck cannot be combined with case selection")
    directory = args.tag or ("native-runner-loss-recovery-2026-12-04-graph-recheck" if args.mode else "native-runner-loss-recovery-2026-12-04")
    cases = tuple(case for case in CASES if case[0] in args.case) if args.case else (CASES[:2] if args.mode else CASES)
    return directory, cases


def main():
    directory, cases = selection(sys.argv[1:])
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

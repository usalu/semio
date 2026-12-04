#!/usr/bin/env python3
"""🧭 Run the native capability and affected selection laws after the new WASI gate opens."""

import argparse
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import time

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
GENERATED = TICKET / "🗑️generated"
EDITOR = "semio-s-artifact-process-process3d-editor"
CASES = (
    ("capability-pair", EDITOR, ("--test", "process3d_interaction_behavior"), "history_capability_selection_keeps_the_installed_machine_pair"),
    ("process-selection", EDITOR, ("--lib",), "history_selection_resolves_only_live_process_entities"),
    ("lowpoly-selection", "semio-s-artifact-lowpoly-lowpoly-editor", ("--test", "lowpoly_commands_transform"), "mesh_rows_name_the_references_of_their_granularity"),
)


def command(package, selector, law):
    return ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test",
            "-p", package, *selector, law, "--", "--nocapture"]


def candidate_running(tag, pid):
    if os.name == "nt":
        listing = subprocess.run(["tasklist", "/FI", f"PID eq {pid}", "/FO", "CSV", "/NH"], capture_output=True, text=True)
        return listing.returncode == 0 and any(len(row) > 1 and row[1] == str(pid) for row in csv.reader(listing.stdout.splitlines()))
    listing = subprocess.run(["ps", "-p", str(pid), "-o", "args="], capture_output=True, text=True)
    return listing.returncode == 0 and tag in listing.stdout


def wait_for_candidate(tag, owner_pid):
    started = GENERATED / f"hub-build-{tag}.txt"
    terminal = GENERATED / f"{tag}-controller.status"
    while True:
        if started.is_file() and "[capacity] admitted command: 1 job(s), 4096 MB reserved" in started.read_text(errors="replace"):
            return
        if terminal.is_file() and terminal.stat().st_size:
            return
        if not candidate_running(tag, owner_pid):
            raise ProcessLookupError(f"Candidate controller for {tag} disappeared before its admission receipt")
        time.sleep(20)


def observed(path, law):
    text = path.read_text(errors="replace")
    source = re.search(r"Source snapshot sha256:([a-f0-9]{12,64})", text)
    passed = re.findall(rf"(?m)^test (?:[\w]+::)*{re.escape(law)} \.\.\. ok[ \t]*$", text)
    return {"law": law, "source": source.group(1) if source else None,
            "passed": len(passed) == 1 and bool(re.search(r"(?m)^test result: ok\.\s+1 passed;\s+0 failed;", text))}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("candidate")
    parser.add_argument("owner_pid", type=int)
    parser.add_argument("run")
    parser.add_argument("--plan", action="store_true")
    args = parser.parse_args()
    if args.owner_pid < 1 or any(not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,40}", tag) for tag in (args.candidate, args.run)):
        parser.error("Expected portable run tags and a live owner PID")
    if args.plan:
        print(json.dumps({name: command(package, selector, law) for name, package, selector, law in CASES}))
        return
    work = GENERATED / args.run
    work.mkdir()
    (work / "owner.pid").write_text(f"{os.getpid()}\n")
    phase, result = "waiting-for-candidate", 1
    try:
        wait_for_candidate(args.candidate, args.owner_pid)
        failed = False
        for name, package, selector, law in CASES:
            phase = name
            output = work / f"{name}.log"
            with output.open("xb") as stream:
                code = subprocess.run(command(package, selector, law), cwd=ROOT, env=os.environ | {"SEMIO_LANGUAGE": "en"},
                                      stdout=stream, stderr=subprocess.STDOUT).returncode
            receipt = observed(output, law) | {"exit": code}
            (work / f"{name}.json").write_text(json.dumps(receipt) + "\n")
            failed |= bool(code or not receipt["source"] or not receipt["passed"])
        phase, result = "complete", int(failed)
    finally:
        (work / "status").write_text(f"{phase} status={result}\n")
    raise SystemExit(result)


if __name__ == "__main__":
    main()

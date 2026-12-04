#!/usr/bin/env python3
"""📶️ Run the Process progress law after the actual current Editor test terminates."""
import argparse
import csv
import os
from pathlib import Path
import re
import subprocess
import time

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
GENERATED = TICKET / "🗑️generated"

def alive(pid):
    if os.name == "nt":
        output = subprocess.check_output(["tasklist", "/FI", f"PID eq {pid}", "/FO", "CSV", "/NH"], text=True)
        return any(len(row) > 1 and row[1] == str(pid) for row in csv.reader(output.splitlines()))
    try:
        os.kill(pid, 0)
        return True
    except ProcessLookupError:
        return False


def verified_progress(exit_code, text):
    """🔎️ Accepts only the named successful test bound to a coherent root."""
    exact = re.search(r"^test (?:[\w]+::)*process_workpiece_progress_exposes_exact_localized_cancellation \.\.\. ok$", text, re.M)
    terminal = re.search(r"^test result: ok\.\s+1 passed;\s+0 failed;", text, re.M)
    binding = re.search(r"^Result is bound to source snapshot sha256:[0-9a-f]{12,64} \(root\)\.$", text, re.M)
    return bool(exit_code == 0 and exact and terminal and binding and "Every file is a complete version, but the set may mix two moments." not in text)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--owner-pid", type=int, action="append", required=True)
    parser.add_argument("--prerequisite-log", type=Path, required=True)
    parser.add_argument("--tag", required=True)
    args = parser.parse_args()
    if any(pid < 2 for pid in args.owner_pid) or not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,60}", args.tag):
        parser.error("a valid PID and portable tag are required")
    claim = GENERATED / f"{args.tag}.claim"
    status = GENERATED / f"{args.tag}.status"
    log = GENERATED / f"{args.tag}.log"
    with claim.open("x", encoding="utf-8") as file:
        file.write(f"{os.getpid()}\n")
    phase, code = "waiting-for-prior-native-owner", 1
    try:
        deadline = time.monotonic() + 28800
        while any(alive(pid) for pid in args.owner_pid):
            if time.monotonic() >= deadline:
                raise TimeoutError("prior native owner did not terminate")
            time.sleep(5)
        text = args.prerequisite_log.read_text(encoding="utf-8", errors="replace")
        exact = re.search(r"^test (?:[\w]+::)*history_selection_resolves_only_live_process_entities \.\.\. ok$", text, re.M)
        terminal = re.search(r"^test result: ok\.\s+1 passed;\s+0 failed;", text, re.M)
        if not exact or not terminal:
            phase = "history-selection-failed"
            raise RuntimeError("Prerequisite failed or has no exact successful terminal evidence; original log preserved")
        phase = "process-progress"
        command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test", "--locked", "-p", "semio-s-artifact-process-process3d-editor", "--test", "process3d_operation_progress", "--", "--nocapture"]
        environment = os.environ | {"SEMIO_LANGUAGE": "en", "SEMIO_SOURCE_SNAPSHOT_MODE": "on", "SEMIO_SOURCE_SNAPSHOT_FRESH": "1"}
        with log.open("x", encoding="utf-8") as output:
            result = subprocess.run(command, cwd=ROOT, env=environment, stdout=output, stderr=subprocess.STDOUT)
        text = log.read_text(encoding="utf-8", errors="replace")
        code = int(not verified_progress(result.returncode, text))
        phase = "complete"
    finally:
        status.write_text(f"{phase} status={code}\n", encoding="utf-8")
    return code


if __name__ == "__main__":
    raise SystemExit(main())

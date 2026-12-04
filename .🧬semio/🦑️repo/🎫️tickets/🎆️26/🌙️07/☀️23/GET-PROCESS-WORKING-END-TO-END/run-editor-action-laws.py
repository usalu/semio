"""🧪 Run the Editor host, snapshot and cancellation laws on one managed snapshot."""

import argparse
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import time

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
GENERATED = TICKET / "🗑️generated"
TARGETS = {
    "process3d_interaction_behavior": (
        "editor_host_events_and_shell_note_settle_without_document_mutation",
        "public_cursor_actions_step_and_clamp_the_mounted_editor",
    ),
    "process3d_example_archive_door": (
        "set_snapshot_loads_through_the_member_less_archive_door",
        "editor_cancels_a_live_add_step_operation",
    ),
}


def command():
    return [
        "repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1",
        "--", "test", "--locked", "-p", "semio-s-artifact-process-process3d-editor",
        *(part for target in TARGETS for part in ("--test", target)),
    ]


def receipt(output, status):
    roots = re.findall(r"(?m)^Result is bound to source snapshot sha256:([a-f0-9]{12,64}) \(root\)\.[ \t]*$", output)
    tests = re.findall(r"(?m)^test (?:\w+::)*(\w+) \.\.\. ok[ \t]*$", output)
    suites = re.findall(r"(?m)^test result: (\w+)\. (\d+) passed; (\d+) failed;", output)
    laws = {law: tests.count(law) for target in TARGETS.values() for law in target}
    passed = (
        status == 0 and len(roots) == 1 and all(count == 1 for count in laws.values())
        and len(suites) == len(TARGETS)
        and all(outcome == "ok" and int(count) > 0 and failed == "0" for outcome, count, failed in suites)
    )
    return {"passed": passed, "exit": status, "roots": roots, "laws": laws, "suites": suites}


def wait_for_writer(directory, seconds):
    deadline = time.monotonic() + seconds
    while not any((directory / name).is_file() and (directory / name).stat().st_size
                  for name in ("capability-pair.json", "status")):
        try:
            os.kill(int((directory / "owner.pid").read_text()), 0)
        except ProcessLookupError:
            return
        if time.monotonic() >= deadline:
            raise TimeoutError("The previous Editor interaction target has not settled")
        time.sleep(10)


def cancel(_signal, _frame):
    raise KeyboardInterrupt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tag")
    parser.add_argument("after")
    parser.add_argument("--wait-seconds", type=int, default=43200)
    parser.add_argument("--law-seconds", type=int, default=14400)
    parser.add_argument("--plan", action="store_true")
    args = parser.parse_args()
    if min(args.wait_seconds, args.law_seconds) <= 0 or any(
        not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,60}", tag) for tag in (args.tag, args.after)
    ):
        parser.error("Use portable tags and positive phase budgets")
    if args.plan:
        print(json.dumps({"targets": TARGETS, "command": command()}))
        return 0
    signal.signal(signal.SIGTERM, cancel)
    output = GENERATED / args.tag
    output.mkdir()
    (output / "owner.pid").write_text(f"{os.getpid()}\n")
    phase, result = "existing-interaction-target", {"passed": False}
    try:
        wait_for_writer(GENERATED / args.after, args.wait_seconds)
        phase = "editor-native-laws"
        log_path = output / "tool.log"
        with log_path.open("xb") as log:
            child = subprocess.Popen(command(), cwd=ROOT, env=os.environ | {
                "SEMIO_LANGUAGE": "en", "SEMIO_SOURCE_SNAPSHOT_FRESH": "1",
            }, stdout=log, stderr=subprocess.STDOUT)
            (output / "repo.pid").write_text(f"{child.pid}\n")
            try:
                status = child.wait(timeout=args.law_seconds)
            except BaseException:
                child.terminate()
                try:
                    child.wait(timeout=45)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait()
                raise
        result = receipt(log_path.read_text(errors="replace"), status)
        phase = "complete"
    finally:
        temporary = output / "status.json.tmp"
        temporary.write_text(json.dumps(result | {"phase": phase}) + "\n")
        temporary.replace(output / "status.json")
    return 0 if result["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())

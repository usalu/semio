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
    return {"obj": TARGET, "paid": CAD}[scope]


def exact_result(scope, value, output):
    """🧾️ Accept one local, executed and source-bound native file result."""
    rows = value.get("files", [])
    snapshots = re.findall(r"^Result is bound to source snapshot sha256:[a-f0-9]{12,64} \(root\)\.$", output, re.MULTILINE)
    if value.get("status") != "passed" or len(rows) != 1 or len(snapshots) != 1:
        return False
    row = rows[0]
    return (row.get("file") == target_for_scope(scope) and not row.get("ranOn")
            and classify(row) == "passed" and row["pass"] >= (3 if scope == "obj" else 1))


def main():
    selector = argparse.ArgumentParser(add_help=False)
    selector.add_argument("--scope", choices=("obj", "paid"), default="obj")
    selected, remaining = selector.parse_known_args()
    args = parse_watch_args(remaining)
    scope = selected.scope
    label = "OBJ" if scope == "obj" else "paid CAD"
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

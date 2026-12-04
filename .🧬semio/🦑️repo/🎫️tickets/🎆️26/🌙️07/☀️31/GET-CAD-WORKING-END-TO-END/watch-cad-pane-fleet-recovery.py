"""🪟️ Re-run the exact CAD pane suite on a signed, caught-up macOS worker."""
import argparse
import json
import os
from pathlib import Path
import runpy
import subprocess
import time

from watch_priority_owners import alive, positive_pid

TICKET = Path(__file__).resolve().parent
RECOVERY = runpy.run_path(str(TICKET / "watch-cad-linux-cas-recovery.py"))
OUT = RECOVERY["OUT"]
PLATFORM = "darwin-arm64"
WORKERS = ("g1-m15", "g1-m17", "g1-m11", "g1-m14")
PANE_FILE = "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧩️suites/👁️view-model/🦀️.rs"
LABEL = "pane-after-backing-recovery-admission-retry"
IMPORT_MEDIA_FILE = PANE_FILE.replace("/👁️view-model/", "/📥️import-media/")
IMPORT_MEDIA_LABEL = "import-media-after-local-capacity"
MAX_ATTEMPTS = 3


def suite_passed(raw, file, minimum, worker=None):
    """🪪️ Require a successful suite result bound to its answering worker."""
    if worker is None:
        worker = raw.get("worker") if isinstance(raw, dict) else None
    if not isinstance(worker, str) or not worker or worker == "any":
        return False
    result = RECOVERY["wire_result"](raw, worker)
    files = result.get("files") if result else None
    if not isinstance(files, list) or len(files) != 1 or not isinstance(files[0], dict):
        return False
    row = files[0]
    return (row.get("file") == file and row.get("status") == "passed"
            and type(row.get("pass")) is int and row["pass"] >= minimum
            and type(row.get("fail")) is int and row["fail"] == 0
            and not row.get("notRun") and not row.get("unverified"))


def pane_passed(raw, worker=None):
    """👁️ Require the pane suite and its addressed-window coverage."""
    return suite_passed(raw, PANE_FILE, 2, worker)


def import_media_passed(raw):
    """📥️ Require the eight media-owner and load-budget laws."""
    return suite_passed(raw, IMPORT_MEDIA_FILE, 8)


def import_media_unrun(raw):
    """🧾️ Accept only the exact Import Media file refused before local execution."""
    if not isinstance(raw, dict):
        return False
    files = raw.get("files")
    if not isinstance(files, list) or len(files) != 1 or not isinstance(files[0], dict):
        return False
    row = files[0]
    return (raw.get("version") == 1 and raw.get("status") == "incomplete"
            and raw.get("counts") == {"passed":0,"failed":0,"skipped":0,"notRun":1}
            and row.get("file") == IMPORT_MEDIA_FILE and row.get("status") == "not-run"
            and row.get("notRun") == "capacity")


def pane_worker_ready(row):
    """🧮️ Require scheduler memory width for the actual native operation."""
    width = row.get("claimWidth")
    if not RECOVERY["preflight_can_start"](row) or not isinstance(width, dict):
        return False
    units, per_file = width.get("memory"), width.get("perFileMegabytes")
    needed = row.get("operationRequiredMemoryMegabytes")
    return (type(units) is int and units >= 0 and type(per_file) is int and per_file > 0
            and type(needed) is int and needed >= RECOVERY["OPERATION_MEMORY_MB"] and units * per_file >= needed)


def pane_retry_reason(raw):
    """🔁️ Retry only a terminal broker fault known to precede test execution."""
    if (not isinstance(raw, dict) or raw.get("version") != 1
            or raw.get("operation") != "test-file" or raw.get("kind") != "fault"):
        return None
    fault = raw.get("fault")
    if not isinstance(fault, dict):
        return None
    code, message = fault.get("code"), fault.get("en")
    if code in ("fleet-store-full", "no-headroom"):
        return code
    if (code == "unavailable" and isinstance(message, str)
            and message.startswith("no worker could take the operation: No other machine has headroom:")):
        return "no-headroom"
    return None


def observation(command, environment=None):
    """📡️ Read a single closed Repo observation or return no evidence."""
    try:
        proc = subprocess.run(command, cwd=RECOVERY["ROOT"], env=environment,
                              capture_output=True, text=True, timeout=40, check=True)
        value = json.loads(proc.stdout)
        return value if isinstance(value, dict) else None
    except (OSError, ValueError, subprocess.SubprocessError):
        return None


def main(import_media=False, after_pid=None):
    """🔬️ Follow admission until the selected full native suite has a verdict."""
    label, file, kind, verify = (IMPORT_MEDIA_LABEL, IMPORT_MEDIA_FILE, "import-media", import_media_passed) if import_media else (LABEL, PANE_FILE, "view-model", pane_passed)
    if import_media:
        prior = OUT / "cad-import-media-test-file-after-history-and-engagement.json"
        if not import_media_unrun(json.loads(prior.read_text())):
            return 2
    before = json.loads((OUT / "cad-cache-backing-recovery-rollout.log").read_text().splitlines()[-1])
    eligible, attempts = None, 0
    with (OUT / f"cad-macos-{label}.log").open("x", encoding="utf-8", buffering=1) as log:
        def say(line):
            print(line, file=log, flush=True)

        say(f"Owner PID {os.getpid()}; awaiting real cache writes and a caught-up macOS worker")
        if after_pid is not None:
            say(f"Waiting for the predecessor fleet owner {after_pid}.")
            while alive(after_pid):
                time.sleep(20)
        deadline = time.monotonic() + 21600
        while time.monotonic() < deadline:
            status = observation(RECOVERY["STATUS"])
            if not status or not RECOVERY["write_recovered"](before, status):
                eligible = None
                time.sleep(20)
                continue
            current = None
            for worker in WORKERS:
                command = RECOVERY["scheduler_worker_command"](worker, PLATFORM)
                environment = {**os.environ, "SEMIO_CAD_GATE_MEMO_ROOT": str(OUT / f"{label}-{worker}")}
                facts = observation(command, environment)
                if facts and pane_worker_ready(facts):
                    current = worker
                    break
            if current is not None and current == eligible:
                dispatch_status = observation(RECOVERY["STATUS"])
                if (dispatch_status and RECOVERY["write_recovered"](before, dispatch_status)
                        and RECOVERY["cache_has_physical_room"](dispatch_status, time.time_ns() // 1_000_000)):
                    say(f"Physical cache headroom and two ready replica samples confirmed for {current}")
                    attempts += 1
                    attempt_label = label if attempts == 1 else f"{label}-{attempts}"
                    if RECOVERY["attempt"](kind, [file], 1800, verify, say,
                                           label=attempt_label, worker="any", platform=PLATFORM,
                                           headroom=facts["operationRequiredMemoryMegabytes"]):
                        return 0
                    reply = RECOVERY["fleet_attempt_output"](kind, attempt_label, PLATFORM).with_suffix(".json")
                    try:
                        reason = pane_retry_reason(json.loads(reply.read_text()))
                    except (OSError, ValueError):
                        return 1
                    if reason is None or attempts >= MAX_ATTEMPTS:
                        return 1
                    if reason == "fleet-store-full":
                        before = dispatch_status
                    subject = "Import Media" if import_media else "Pane"
                    say(f"{subject} admission refused ({reason}); waiting for fresh evidence before attempt {attempts + 1}")
                    eligible = None
                    time.sleep(20)
                    continue
            eligible = current
            time.sleep(20)
        say("Timed out while waiting for cache and worker admission")
        return 124


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--import-media", action="store_true")
    parser.add_argument("--after-pid", type=positive_pid)
    args = parser.parse_args()
    raise SystemExit(main(args.import_media, args.after_pid))

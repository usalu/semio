"""⏳ Replay the exact paid CAD test-file after the observed registry compile failure."""
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import time

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
PARENT = runpy.run_path(str(HERE / "watch-paid-root-recovery.py"))
ROOT = PARENT["ROOT"]
OUT = PARENT["GENERATED"]
FILE = PARENT["CAD"]
JOB = "baee5bae-46b3-41aa-9bc5-544a59f0dd96"
KEY = f"test-file {FILE}#ed897ace19a2@07e947b3708181d5"
OWNER = OUT / "cad-paid-registry-recovery-watch.log"
RESULT = OUT / "cad-paid-registry-recovery-result.json"
OUTPUT = OUT / "cad-paid-registry-recovery-test-file.log"
CLAIM = OUT / "cad-paid-registry-recovery.claim.json"
OLD_LOG = OUT / "cad-paid-root-recovery-after-runner-lost-0.log"
CUSTODY = OUT / "paid-cad-obsolete-registry-source-custody.json"
WAIT = (75199, 75176, 68386, 71821, 74659, 79118, 24913, 24867, 3056, 73547)


def exact_failure(status):
    """🧾 Require this failed scheduler job after all same-file requests retire."""
    prefix = f"test-file {FILE}#"
    if any(str(row.get("key", "")).startswith(prefix) for row in status["running"] + status["queued"]):
        return False
    return sum(row.get("jobId") == JOB and row.get("key") == KEY and row.get("exit") == "failed"
               for row in status["finished"]) == 1


def registry_failure(lines, snapshot):
    """🔎 Bind the observed compiler failure to its original frozen source."""
    source = False
    errors = 0
    failed = False
    for line in lines:
        if line.startswith("Source snapshot "):
            label = line.split()[2].rstrip(":")
            if snapshot.startswith(label):
                source = True
        if line.startswith("error[E0433]: cannot find `SnapshotReadRegistryHandle` in `snapshot_read`"):
            errors += 1
        if line.startswith('error: could not compile `semio-s-artifact-cad-cad-editor` (test "cad_editor_commands_lanes")'):
            failed = True
    return source and errors >= 2 and failed


def evidence():
    """🔏 Require the observed old compile error and the actual corrected fixture."""
    source = json.loads(CUSTODY.read_bytes())
    if source.get("paidJob") != JOB or source.get("source") != FILE:
        raise ValueError("Held paid source is from another scope")
    with OLD_LOG.open(encoding="utf-8", errors="replace") as stream:
        if not registry_failure(stream, source["snapshot"]):
            raise ValueError("The exact registry compile failure is absent")
    current = (ROOT / FILE).read_text(encoding="utf-8")
    if "store::os_store::snapshot_read::SnapshotReadRegistryHandle" in current or current.count("protocol::SnapshotReadRegistryHandle::new()") != 2:
        raise ValueError("The exact fixture correction is absent")
    status = json.loads(subprocess.run(
        ["repo", "scheduler", "status", "--json", "--lang=en"], cwd=ROOT, capture_output=True,
        text=True, timeout=30, check=True,
    ).stdout)
    if not exact_failure(status):
        raise ValueError("Exact predecessor failure is unavailable or target already active")
    return {"version": 1, "failedJob": JOB, "failedSnapshot": source["snapshot"], "file": FILE}


def main():
    with OWNER.open("x", encoding="utf-8", buffering=1) as stream:
        def say(line):
            print(line, file=stream, flush=True)
        say(f"Current paid CAD recovery owner PID {os.getpid()}; awaiting {list(WAIT)}")
        query = ["repo", "tools", "exec", "--light", "bun", "--", "-e",
                 'const p=require("./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts");process.stdout.write(p.hostWardenDirectoryV1())']
        try:
            warden = Path(subprocess.run(query, cwd=ROOT, capture_output=True, check=True, text=True, timeout=30).stdout.strip())
            if not PARENT["wait_clear"](WAIT, warden, time.monotonic() + 28800, say):
                return 124
            initial = evidence()
            if RESULT.exists() or OUTPUT.exists():
                raise ValueError("Replacement result already exists")
            with CLAIM.open("x", encoding="utf-8") as file:
                json.dump(initial, file, ensure_ascii=False)
                file.flush()
                os.fsync(file.fileno())
            if initial != evidence():
                raise ValueError("The original failure changed after claiming")
            command = ["repo", "test-file", "--lang=en", "--json", "--", FILE]
            env = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_TICKET_DIR": str(HERE),
                   "SEMIO_TEST_FILE_OFFLOAD": "never", "SEMIO_TEST_FILE_RESULT": str(RESULT)}
            with OUTPUT.open("x", encoding="utf-8") as child_log:
                say("Starting the exact corrected paid CAD test-file")
                code = PARENT["run_owned"](command, env, child_log)
            passed = code == 0 and PARENT["exact_retry_result"](RESULT, FILE)
            say(f"Exact paid CAD result {'PASS' if passed else 'UNVERIFIED OR FAILED'}; exit {code}")
            return 0 if passed else code or 2
        except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
            say(f"SKIPPED: paid CAD recovery refused: {error}")
            return 2


if __name__ == "__main__":
    raise SystemExit(main())

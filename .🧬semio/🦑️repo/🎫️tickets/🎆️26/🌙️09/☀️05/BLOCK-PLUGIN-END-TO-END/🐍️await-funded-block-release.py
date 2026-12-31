"""🏗️ Run the exact Block-to-Puzzle release chain when the local host can fund it."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import subprocess
from time import sleep

TICKET = Path(__file__).parent
MEMORY = 1792
RUN = re.compile(r"^Run (20[A-Za-z0-9-]+): output and log")
MAKE_BLOCK = "Waiting for in-flight release prerequisites"
MAKE_PUZZLE = "Starting repo ./📜️script.ts components describe puzzle"
CAPACITY_REFUSAL = "Capacity execution failed"


def wait_for_capacity(environment):
    """🎟️ Watch the native ledger before requesting the producer's memory and disk."""
    prior = None
    while True:
        result = subprocess.run(["repo", "capacity", "status", "--json", "--summary"], env=environment,
                                capture_output=True, text=True, encoding="utf-8", check=True)
        state = json.loads(result.stdout)
        disk = state.get("disk") or {}
        headroom = state["headroomMegabytes"]
        if state["sampleFresh"] and headroom >= MEMORY and disk.get("level") != "hard":
            return
        reason = (state["sampleFresh"], headroom // 256 * 256, disk.get("level"))
        if reason != prior:
            print(f"Waiting for a fresh capacity sample with {MEMORY} MB headroom and writable disk (current headroom {headroom} MB; disk {reason[2]})", flush=True)
            prior = reason
        sleep(30)


def managed_run(command, environment, workload_marker=None):
    """🧾️ Follow one managed run and retry only a pre-work capacity refusal."""
    while True:
        if workload_marker is not None:
            wait_for_capacity(environment)
        run_id = None
        started = refused = False
        with subprocess.Popen(command, env=environment, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                              text=True, encoding="utf-8", errors="replace") as process:
            for line in process.stdout:
                print(line, end="", flush=True)
                match = RUN.match(line)
                if match is not None and run_id is None:
                    run_id = match[1]
                started |= workload_marker is not None and line.startswith(workload_marker)
                refused |= line.startswith(CAPACITY_REFUSAL)
            code = process.wait()
        if code == 0:
            if run_id is None:
                raise RuntimeError("The managed command did not report its run identifier")
            return run_id
        if workload_marker is None or started or not refused or code == 130:
            raise subprocess.CalledProcessError(code, command)
        print("Producer did not start. Waiting for capacity before retrying.", flush=True)
        sleep(30)


def main():
    """🌐️ Publish through the exact build, mounted consumer and site receipts."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--promote-to", required=True, type=Path)
    args = parser.parse_args()
    destination = args.promote_to.resolve(strict=True)
    baseline = sha256((destination / ".semio-site.json").read_bytes()).hexdigest()
    environment = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_OFFLOAD": "never", "SEMIO_UNIT_CACHE_REMOTE": "off"}
    environment.pop("SEMIO_REPO_SEAL", None)
    python = ["repo", "tools", "exec", "--light", "python", "--", "-B"]
    handoff = [*python, str(TICKET / "🐍️verify-release-puzzle-handoffs.py")]
    block_run = managed_run([
        "repo", "capacity", "run", f"--memory={MEMORY}", "--cpu=1", "--",
        *python, str(TICKET / "🐍️build-current-block-candidate.py"), "--smoke",
    ], environment, MAKE_BLOCK)
    handoff_run = managed_run([
        *handoff, "--block-run", block_run, "--block-candidate-from-run", "--build-puzzle-after-block",
    ], environment, MAKE_PUZZLE)
    managed_run([
        *handoff, "--block-run", block_run, "--promote-after-handoff-run", handoff_run,
        "--promote-to", str(destination), "--expected-destination-receipt", baseline,
    ], environment)


if __name__ == "__main__":
    main()

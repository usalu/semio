import hashlib
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import sys
import time

CUT = "5f47d07cc8c22f8015836e29c9339a5df1602e97f4651a768741796f7ce87e32"
SOURCE_ROOT = Path("/Users/ueli/.lv/o/3f08/c/5f47d07cc8c2")
REPO_SHA = "358e9c5593706ae0ed0b2ce47ea725108ef063a7db9f39aad0b1b2e9aff4c347"
MEMORY = 2048
PORT = 16309
PRIOR_RUN = "20261210T032511468Z-60296-odt2h3"
HOLD_RUN = "20261210T032130438Z-4445-00xlgf"
RUNS = Path(".cache/f/runs")
TICKET = Path(__file__).resolve().parent


def read_hold():
    owner = RUNS / HOLD_RUN
    status = json.loads((owner / "run.json").read_bytes())
    if status["state"] != "running":
        raise RuntimeError("The exact browser source hold has ended")
    with (owner / "output.log").open() as log:
        hold = next(json.loads(line) for line in log if line.startswith('{"status":"held",'))
    if hold["digest"] != CUT or Path(hold["sourceRoot"]) != SOURCE_ROOT:
        raise RuntimeError("The browser source hold changed identity")
    os.kill(hold["pid"], 0)


def admission_ready(status):
    host = status["host"]
    result = status["evaluation"]
    return (
        host["pressure"] == "normal"
        and result["headroomMegabytes"] >= MEMORY
        and result["reachableMegabytes"] >= MEMORY
    )


def main(repo, mode):
    if mode not in ("--probe", "--wait"):
        raise ValueError("Expected --probe or --wait")
    with repo.open("rb") as binary:
        if hashlib.file_digest(binary, "sha256").hexdigest() != REPO_SHA:
            raise RuntimeError("The managed repo CLI changed identity")
    prior = json.loads((RUNS / PRIOR_RUN / "run.json").read_bytes())
    if prior["state"] != "failed" or prior["exitCode"] != 2:
        raise RuntimeError("The prior exact browser launch is not a terminal admission failure")
    if mode == "--wait":
        lock = TICKET / "🗑️generated" / "browser-5f47-retry.owner"
        lock.parent.mkdir(exist_ok=True)
        descriptor = os.open(lock, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
        with os.fdopen(descriptor, "w") as owner:
            owner.write(f"{os.getpid()}\n")
    else:
        lock = None
    try:
        while True:
            read_hold()
            status = json.loads(subprocess.check_output([repo, "capacity", "status", "--json"], timeout=15))
            ready = admission_ready(status)
            evaluation = status["evaluation"]
            print(json.dumps({
                "stage": "ready" if ready else "waiting-capacity",
                "headroomMiB": evaluation["headroomMegabytes"],
                "reachableMiB": evaluation["reachableMegabytes"],
                "requestedMiB": MEMORY,
            }), flush=True)
            if mode == "--probe":
                return 0 if ready else 3
            if ready:
                break
            time.sleep(20)
        read_hold()
        subprocess.run(
            [sys.executable, TICKET / "verify-bim-source-cut.py", SOURCE_ROOT, CUT,
             TICKET / "bim-repaired-closure-pins-0320.json"], check=True,
        )
        with socket.socket() as test:
            test.bind(("127.0.0.1", PORT))
        env = dict(os.environ, S_OS_PORT=str(PORT), DEVCONTAINER="false", SEMIO_LOCKED_LOCALE="en",
                   SEMIO_REPO_BINARY=str(repo), PATH=str(repo.parent) + os.pathsep + os.environ["PATH"])
        print("Starting the exact retained-cut browser publication through managed admission.", flush=True)
        return subprocess.run(
            [repo, "capacity", "run", f"--memory={MEMORY}", "--cpu=1", "--jobs=1", "--",
             repo, "./📜️script.ts", "dev", "playground", "bim", "react", "prototype", f"--source-cut={CUT}"],
            env=env,
        ).returncode
    finally:
        if lock is not None:
            lock.unlink(missing_ok=True)


def terminate(number, _frame):
    raise SystemExit(128 + number)


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, terminate)
    raise SystemExit(main(Path(sys.argv[1]), sys.argv[2]))

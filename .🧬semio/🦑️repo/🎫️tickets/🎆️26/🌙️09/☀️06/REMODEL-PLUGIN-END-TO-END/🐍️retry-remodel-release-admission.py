"""🎫️ Retry the governed native Remodel release after an exact capacity deferral."""
import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys
import time


TICKET = Path(__file__).resolve().parent
RECORDS = TICKET / "🗑️generated" / "28"
DEFERRAL = re.compile(
    r"^\[implementation\] repo dev browser-site remodel release needs an implementation "
    r"sealed from the current live tree and none could be promoted \(status error; "
    r"The tooling publication did not get (\d+) MB in \d+ s and is deferred\."
)


def terminal_owner_status(records):
    """🧾️ Require a single complete native owner exit from an attempt log."""
    watch = records / "native-browser-site-watch.log"
    if not watch.is_file():
        return None
    terminal = "Native browser-site owner exited "
    rows = [line.removeprefix(terminal) for line in watch.read_text().splitlines() if line.startswith(terminal)]
    return int(rows[0]) if len(rows) == 1 and rows[0].isdigit() else None


def deferred_memory(records):
    """🔏️ Find a single explicit admission deferral from a refused native owner."""
    if terminal_owner_status(records) != 75:
        return None
    native = records / "governed-native-browser-site.log"
    if not native.is_file():
        return None
    matches = [match for line in native.read_text().splitlines() if (match := DEFERRAL.match(line))]
    return int(matches[0][1]) if len(matches) == 1 else None


def capacity_ready(free, floor, pressure, headroom, requested, waited, recheck):
    """📐️ Select an ordinary retry without bypassing the actual admission queue."""
    return free >= floor and pressure == "normal" and (headroom >= requested or waited >= recheck)


def wait_capacity(state, floor, requested, environment):
    """⏳️ Wait for disk and a useful memory retry window."""
    started = time.monotonic()
    report_at = started
    while True:
        free = shutil.disk_usage(state).free
        try:
            snapshot = subprocess.run(["repo", "capacity", "status", "--json"], env=environment,
                                      capture_output=True, text=True, timeout=15, check=True)
            status = json.loads(snapshot.stdout)
            pressure = status["host"]["pressure"]
            headroom = status["evaluation"]["headroomMegabytes"]
        except (subprocess.SubprocessError, ValueError, KeyError) as error:
            print(f"Capacity observation unavailable: {error}", flush=True)
            time.sleep(20)
            continue
        now = time.monotonic()
        if capacity_ready(free, floor, pressure, headroom, requested, now - started, 300):
            return
        if now >= report_at:
            print(f"Waiting for release retry: {free} of {floor} disk bytes, "
                  f"{headroom} of {requested} MB memory headroom, host pressure {pressure}.", flush=True)
            report_at = now + 60
        time.sleep(20)


def run_attempt(records, pages, environment):
    """🤝️ Run the exact native owner and same-attempt verifier together."""
    records.mkdir()
    with (records / "native-browser-site-watch.log").open("xb") as watch, (records / "verify-sidecar.log").open("xb") as proof:
        owner = subprocess.Popen([sys.executable, "-I", str(TICKET / "🐍️await-native-browser-site.py"),
                                  "--compiler-placement=repository"], env=environment, stdout=watch, stderr=subprocess.STDOUT)
        verifier = None
        try:
            verifier = subprocess.Popen([sys.executable, "-I", str(TICKET / "🐍️verify-and-install-native-remodel.py"),
                                         str(owner.pid), str(pages)], env=environment, stdout=proof, stderr=subprocess.STDOUT)
            print(f"{records.name}: native owner {owner.pid}, verification sidecar {verifier.pid}", flush=True)
            return owner.wait(), verifier.wait()
        except BaseException:
            for process in (owner, verifier):
                if process is not None and process.poll() is None:
                    process.send_signal(signal.SIGINT)
            for process in (owner, verifier):
                if process is not None:
                    process.wait()
            raise


def main():
    """🚦️ Retry only the known tooling deferral from a previous complete attempt."""
    parser = argparse.ArgumentParser()
    parser.add_argument("previous")
    parser.add_argument("state", type=Path)
    parser.add_argument("pages", type=Path)
    parser.add_argument("floor", type=int)
    parser.add_argument("--start", action="store_true", help="start immediately after a previously refused attempt")
    args = parser.parse_args()
    state, pages = args.state.resolve(strict=True), args.pages.resolve(strict=True)
    if args.floor <= 0 or re.fullmatch(r"[a-z0-9][a-z0-9-]{0,31}", args.previous) is None:
        parser.error("A prior named attempt and a positive disk floor are required")
    environment = dict(os.environ, SEMIO_LANGUAGE="en", SEMIO_MACHINE_STATE_DIRECTORY=str(state))
    environment.pop("SEMIO_REPO_INSTALL_SOURCE", None)
    current = RECORDS / args.previous
    if args.start and terminal_owner_status(current) in (None, 0):
        parser.error("An explicit restart requires a finished unsuccessful owner")
    start_now = args.start
    while True:
        if not start_now:
            requested = deferred_memory(current)
            if requested is None:
                print(f"{current.name}: inspect the terminal records for the next exact release state.", flush=True)
                return 75
            wait_capacity(state, args.floor, requested, environment)
        start_now = False
        stamp = datetime.now(timezone.utc).strftime("%d%H%M%S")
        current = RECORDS / f"native-retry-{stamp}-{os.getpid()}"
        owner, verifier = run_attempt(current, pages, dict(environment, SEMIO_REMODEL_ATTEMPT=current.name))
        if not (owner or verifier):
            return 0
        if owner != 75:
            return owner or verifier


if __name__ == "__main__":
    raise SystemExit(main())

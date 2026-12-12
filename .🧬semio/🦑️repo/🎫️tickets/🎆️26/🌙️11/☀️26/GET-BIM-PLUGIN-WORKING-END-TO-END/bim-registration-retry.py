"""🎫️ Replay incomplete BIM Stdio routes once the installed worker can run them."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time


def require(condition, message):
    if not condition:
        raise SystemExit(message)


cli = argparse.ArgumentParser(description=__doc__)
cli.add_argument("previous_run")
cli.add_argument("wait_seconds", type=int)
options = cli.parse_args()
require(re.fullmatch(r"\d{8}T\d{9}Z-\d+-[a-z0-9]{6}", options.previous_run), "Invalid previous managed run")
require(1 <= options.wait_seconds <= 5400, "Invalid wait duration")

test_root = "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🧪️tests"
routes = [f"{test_root}/{name}/🦀️.rs" for name in ("🗂️registered-surfaces", "🏗️ifc-round-trip")]
run = Path(".cache/f/runs") / options.previous_run
base = Path.home() / ".local/share/semio/repo"
generation = "76833ffcba2bf2d3ff6d53952481b4595c576cb0191259f6dca5b38236ded21f"
binary = base / "g" / generation / "repo"
env = {**os.environ, "SEMIO_REPO_SELF_REINSTALL": "off"}


def wait_until(check, message):
    deadline = time.monotonic() + options.wait_seconds
    announced = False
    while not check():
        if not announced:
            print(message, flush=True)
            announced = True
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            print("Stdio retry observation deadline reached.")
            sys.exit(3)
        time.sleep(min(20, remaining))


def previous_replay_finished():
    status = json.loads((run / "run.json").read_bytes())
    require(status["id"] == options.previous_run, "Previous managed run identity mismatch")
    if status["state"] == "running":
        return False
    require(status["state"] in ("finished", "failed") and status["exitCode"] in (0, 1),
            "Previous replay did not yield a normal managed outcome.")
    return True


def active_release_matches():
    return json.loads((base / "current.json").read_bytes())["generation"] == generation


def has_test_capacity():
    require(active_release_matches(), "The active release changed.")
    try:
        snapshot = subprocess.check_output([str(binary), "capacity", "status", "--json"], env=env, timeout=30)
    except (subprocess.CalledProcessError, subprocess.TimeoutExpired):
        return False
    state = json.loads(snapshot)
    return state["host"]["pressure"] == "normal" and state["evaluation"]["headroomMegabytes"] >= 1403


wait_until(previous_replay_finished, "awaiting-previous-replay")
with (run / "output.log").open(encoding="utf-8", errors="replace") as log:
    outcomes = [json.loads(line) for line in log if line.startswith('{"state": "registered-route-exit"')]
incomplete = []
for route in routes:
    exits = [event["status"] for event in outcomes if event["route"] == route]
    require(exits in ([0], [3]), "The previous replay lacks one recognized outcome for " + route)
    if exits == [3]:
        incomplete.append(route)
require(incomplete, "The previous replay has no incomplete Stdio route.")
print(json.dumps({"state": "verified-incomplete-routes", "routes": incomplete}, ensure_ascii=False), flush=True)

exit_code = 0
for route in incomplete:
    wait_until(has_test_capacity, "awaiting-memory")
    with binary.open("rb") as installed:
        digest = hashlib.file_digest(installed, "sha256").hexdigest()
    require(digest == "06416b1f5d402373304ef551900c9d395da19d91871ce69425580060f371f74a", "The installed executable changed.")
    require(active_release_matches(), "The active release changed.")
    print(json.dumps({"state": "starting-registered-replay", "route": route}, ensure_ascii=False), flush=True)
    finished = subprocess.run([str(binary), "test-file", "--json", "--", route], env=env, check=False)
    print(json.dumps({"state": "registered-route-exit", "route": route, "status": finished.returncode}, ensure_ascii=False), flush=True)
    if finished.returncode != 0:
        exit_code = 1

sys.exit(exit_code)

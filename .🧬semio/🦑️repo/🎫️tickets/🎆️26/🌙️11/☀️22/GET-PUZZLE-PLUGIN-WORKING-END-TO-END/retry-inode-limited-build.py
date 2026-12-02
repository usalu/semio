"""🧰 Retry inode exhaustion after the workspace and host can carry a warm build."""

from argparse import ArgumentParser, REMAINDER
import json
import os
from pathlib import Path
import subprocess
from time import monotonic, sleep

parser = ArgumentParser()
parser.add_argument("--minimum-inodes", type=int, default=24_000)
parser.add_argument("--wait-seconds", type=int, default=300)
parser.add_argument("--minimum-host-headroom", type=int, default=0)
parser.add_argument("--stable-host-seconds", type=int, default=0)
parser.add_argument("log", type=Path)
parser.add_argument("command", nargs=REMAINDER)
options = parser.parse_args()
log = options.log.resolve()
assert "🗑️generated" in log.parts and log.parent.is_dir()
assert options.command and options.command[0] == "repo"


def host_headroom():
    if not options.minimum_host_headroom:
        return None, False
    env = dict(os.environ)
    env.pop("XDG_CACHE_HOME", None)
    status = subprocess.run(["repo", "capacity", "status", "--json"], env=env, capture_output=True, text=True, timeout=10)
    report = json.loads(status.stdout[status.stdout.index("{"):])
    return report["evaluation"]["headroomMegabytes"], bool((report.get("warden") or {}).get("hold"))


def admit_workspace():
    start = monotonic()
    next_report = start
    eligible_since = None
    while True:
        inodes = os.statvfs(log.parent).f_favail if hasattr(os, "statvfs") else None
        try:
            headroom, hold = host_headroom()
        except (ValueError, KeyError, subprocess.TimeoutExpired):
            headroom, hold = None, bool(options.minimum_host_headroom)
        enough_inodes = inodes is None or inodes >= options.minimum_inodes
        enough_headroom = not options.minimum_host_headroom or (
            not hold and headroom is not None and headroom >= options.minimum_host_headroom
        )
        now = monotonic()
        if enough_inodes and enough_headroom:
            if eligible_since is None:
                eligible_since = now
            if now - eligible_since >= options.stable_host_seconds:
                return inodes if inodes is not None else "unreported"
        else:
            eligible_since = None
        if now - start >= options.wait_seconds:
            raise SystemExit(f"Build admission still pending. Inodes {inodes}; headroom {headroom} MB; warden hold {hold}")
        if now >= next_report:
            print(f"Waiting for build admission. Inodes {inodes}; headroom {headroom} MB; warden hold {hold}", flush=True)
            next_report = now + 60
        sleep(10)


for attempt in range(1, 4):
    available = admit_workspace()
    print(f"Starting warm build attempt {attempt} with {available} available inodes", flush=True)
    with log.open("wb") as output:
        result = subprocess.run(options.command, stdout=output, stderr=subprocess.STDOUT)
    if result.returncode == 0:
        raise SystemExit(0)
    with log.open("rb") as output:
        output.seek(max(0, log.stat().st_size - 524_288))
        errors = output.read()
    if attempt == 3 or b"No space left on device" not in errors:
        raise SystemExit(result.returncode)
    failed = log.with_name(f"{log.stem}.attempt-{attempt}{log.suffix}")
    log.replace(failed)
    print(f"Previous attempt reported no space left. Receipt: {failed.name}", flush=True)

"""Identify visible, exact dependency image holders around one registered maintenance run."""
import json
import os
from pathlib import Path
import plistlib
import re
import subprocess
import sys
import time

ROOT = Path(".cache/b/d").resolve()
MOUNT = ROOT / "m"
TARGET = "repo-cache-reset:cache-reclaim-dependencies"
SAFE_TAG = re.compile(r"[A-Za-z0-9._+ -]{1,60}")


def emit(**event):
    print(json.dumps({"epochMs": time.time_ns() // 1_000_000, **event}), flush=True)


def inventory():
    result = subprocess.run(
        ["repo", "tools", "exec", "--light", "hdiutil", "--", "info", "-plist"],
        capture_output=True, timeout=12, check=True,
    )
    paths = []
    for image in plistlib.loads(result.stdout)["images"]:
        if Path(image["image-path"]) != ROOT / "fixed.dmg":
            continue
        entities = image["system-entities"]
        if not any(row.get("mount-point") == str(MOUNT) for row in entities):
            continue
        paths.append(tuple(row["dev-entry"] for row in entities if re.fullmatch(r"/dev/disk[0-9]+", row.get("dev-entry", ""))))
    if len(paths) != 1 or len(paths[0]) != 2 or MOUNT.stat().st_dev == ROOT.stat().st_dev:
        raise RuntimeError("The exact mounted dependency image did not yield two verified disk nodes.")
    return paths[0]


def identity(pid):
    try:
        result = subprocess.run(
            ["/bin/ps", "-p", str(pid), "-o", "ppid=,lstart=,comm="],
            capture_output=True, timeout=1.5, text=True, check=True,
        ).stdout.strip().split(maxsplit=6)
    except (subprocess.SubprocessError, OSError):
        return None
    if len(result) != 7:
        return None
    name = Path(result[-1]).name
    return {"ppid": int(result[0]), "start": " ".join(result[1:6]), "command": name if SAFE_TAG.fullmatch(name) else "other"}


def sample(label, args, index):
    start = time.time_ns() // 1_000_000
    try:
        result = subprocess.run(
            ["/usr/sbin/lsof", "-nP", "-Fpcf", *args],
            capture_output=True, timeout=1.5, text=True, errors="replace",
        )
    except (subprocess.TimeoutExpired, OSError):
        emit(sample=index, probe=label, startMs=start, state="unknown")
        return
    rows = {}
    pid = None
    state = "unknown"
    if result.returncode == 0 and not result.stderr and len(result.stdout) <= 8192:
        for line in result.stdout.splitlines():
            if line[:1] == "p" and line[1:].isdigit():
                pid = int(line[1:])
                rows.setdefault(pid, set())
            elif pid and line[:1] == "f":
                kind = line[1:]
                rows[pid].add(kind if kind in {"cwd", "rtd", "txt", "mem"} else "descriptor")
        state = "visible-holders" if rows else "unknown"
    elif result.returncode == 1 and not (result.stdout or result.stderr):
        state = "no-visible-holders"
    holders = [
        {"pid": pid, "classes": sorted(classes), "identity": identity(pid)}
        for pid, classes in sorted(rows.items())[:12]
    ]
    emit(sample=index, probe=label, startMs=start, state=state, holders=holders)


def main():
    if sys.platform != "darwin" or sys.argv[1:] not in ([], ["--observe-only"]):
        raise SystemExit(2)
    devices = inventory()
    probes = (("mount", ["+f", "--", str(MOUNT)]), ("device", ["--", *devices]))
    for label, args in probes:
        sample(label, args, 0)
    emit(event="observation-ready")
    if sys.argv[1:]:
        return
    owner = subprocess.Popen(["repo", "run", TARGET])
    emit(event="owner-started", ownerPid=owner.pid)
    started = time.monotonic()
    try:
        for index in range(1, 45):
            for label, args in probes:
                sample(label, args, index)
            if owner.poll() is not None or time.monotonic() - started > 38:
                break
            time.sleep(0.65)
        emit(event="observation-ended", ownerStillRunning=owner.poll() is None)
        code = owner.wait()
        emit(event="owner-terminal", exitCode=code)
        raise SystemExit(code)
    except KeyboardInterrupt:
        owner.wait()
        raise


if __name__ == "__main__":
    main()

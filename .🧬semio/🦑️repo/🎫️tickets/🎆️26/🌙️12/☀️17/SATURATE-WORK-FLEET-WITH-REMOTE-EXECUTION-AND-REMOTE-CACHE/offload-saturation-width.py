"""Steers a running `offload-saturation-baseline.ts` every 30 s. The width follows `<width-file>.target` one level at a time.
It goes back one level when a worker newly reaches memory `danger`, a landing on the hub says the fleet could not take its
gate, or the hub's own offload units are declined clearly more often than their long-run share; after five quiet minutes it
rises again. Workers below 9 GB of disk or at `danger` get no requests, the hub never; width 0 while the hub is at `danger`
or below 28 GiB of disk.

Usage: python3 offload-saturation-width.py <root> <width-file> <samples.jsonl> <scheduler.jsonl>
"""

import glob
import json
import os
import shutil
import sys
import time

root, width_file, samples, scheduler = sys.argv[1:]
origins = "/Users/Shared/semio-store/v1/origins"
hub = "g1-server"
levels = [4, 8, 12, 16, 32]
quiet_seconds = 300


def read(path):
    try:
        with open(path, encoding="utf-8") as file:
            return json.load(file), time.time() - os.path.getmtime(path)
    except (OSError, ValueError):
        return {}, None


def write(path, text):
    with open(path + ".tmp", "w", encoding="utf-8") as file:
        file.write(text)
    os.replace(path + ".tmp", path)


def number(path, fallback):
    value, _ = read(path)
    return value if isinstance(value, int) else fallback


def size(name):
    try:
        return os.path.getsize(f"{root}/.cache/f/offload-counters/{name}")
    except OSError:
        return 0


def landing_refusals(since):
    found = 0
    for path in glob.glob(f"{root}/.cache/f/runs/*/output.log"):
        try:
            if os.path.getmtime(path) < since:
                continue
            with open(os.path.dirname(path) + "/run.json", encoding="utf-8") as file:
                if "repo land" not in json.load(file).get("command", ""):
                    continue
            with open(path, encoding="utf-8", errors="replace") as file:
                found += sum(("has headroom" in line or "no headroom" in line) and "not Ready" not in line for line in file)
        except (OSError, ValueError):
            pass
    return found


long_run = (size("refused") + size("fellBack")) / max(1, size("out") + size("refused") + size("fellBack"))
history, index, quiet, danger_before, landing_before = [], None, time.time(), None, None
started = time.time()
while True:
    now = time.time()
    try:
        with open(scheduler, encoding="utf-8") as file:
            last = json.loads([line for line in file if line.endswith("\n")][-1])
    except (OSError, IndexError, ValueError):
        last = {}
    serving = [row["origin"] for row in last.get("workers", []) if row["serves"]]
    disk, danger = {}, set()
    for origin in os.listdir(origins):
        host, _ = read(f"{origins}/{origin}/host.json")
        memory, age = read(f"{origins}/{origin}/memory.json")
        free = host.get("disk", {}).get("freeBytes")
        if origin in serving and free is not None:
            disk[origin] = round(free / 1e9, 1)
        if age is not None and age < 180 and memory.get("level") == "danger":
            danger.add(origin)
    excluded = sorted({origin for origin, free in disk.items() if free < 9} | danger | {hub})
    usable = [origin for origin in serving if origin not in excluded]
    write(width_file + ".serving", "".join(f"{origin}\n" for origin in usable))
    write(width_file + ".allow", "".join(f"{origin}\n" for origin in usable) if set(excluded) - {hub} else "")
    hub_free = round(shutil.disk_usage("/System/Volumes/Data").free / 2**30, 1)
    counters = (now, size("out"), size("refused") + size("fellBack"))
    history = [row for row in history if now - row[0] <= quiet_seconds] + [counters]
    out, declined = counters[1] - history[0][1], counters[2] - history[0][2]
    share = declined / (out + declined) if out + declined else 0
    landing = landing_refusals(started)
    reasons = []
    if danger_before is not None and danger - danger_before - {hub}:
        reasons.append("danger " + ",".join(sorted(danger - danger_before - {hub})))
    if landing_before is not None and landing > landing_before:
        reasons.append("landing declined")
    if out + declined >= 20 and share > long_run + 0.1:
        reasons.append("agents declined")
    danger_before, landing_before = danger, landing
    target = levels.index(number(width_file + ".target", levels[0]))
    if index is None:
        index = target
    elif reasons:
        if now - quiet >= 60:
            index = max(0, index - 1)
        quiet = now
    elif index > target:
        index = target
    elif index < target and now - quiet >= (quiet_seconds if quiet > started else 0):
        index += 1
    paused = hub in danger or hub_free < 28
    write(width_file, f"{0 if paused else levels[index]}\n")
    row = {"at": time.strftime("%Y-%m-%dT%H:%M:%S"), "target": levels[target], "width": 0 if paused else levels[index], "back": reasons, "agentOut": out, "agentDeclined": declined, "agentLongRun": round(long_run, 2), "serving": len(serving), "usable": len(usable), "executing": last.get("executing"), "queued": last.get("queued"), "danger": sorted(danger), "excluded": excluded, "hubFreeGiB": hub_free, "minDisk": min(disk.values(), default=None)}
    with open(samples, "a", encoding="utf-8") as file:
        file.write(json.dumps(row) + "\n")
    time.sleep(30)

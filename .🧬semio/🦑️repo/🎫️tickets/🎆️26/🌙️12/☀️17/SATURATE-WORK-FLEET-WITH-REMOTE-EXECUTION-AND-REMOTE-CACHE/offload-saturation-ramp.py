"""Samples the fleet every 30 s and steers `offload-saturation-baseline.ts`: raises the width one step every five minutes while less than a third of the answers are refusals and no worker is at memory `danger`, pins requests away from workers below 9 GB of disk or at `danger`, and writes width 0 while the hub is at `danger` or below 28 GiB of disk.

Usage: python3 offload-saturation-ramp.py <results.jsonl> <width-file> <samples.jsonl> <scheduler.jsonl>
A `<width-file>.hold` file with a number sets the width.
"""

import json
import os
import shutil
import sys
import time

results, width_file, samples, scheduler = sys.argv[1:]
origins = "/Users/Shared/semio-store/v1/origins"
hub = "g1-server"
steps = [4, 8, 16, 24, 32, 48, 64]
step_seconds = 300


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


def lines(path):
    try:
        with open(path, encoding="utf-8") as file:
            return [json.loads(line) for line in file if line.endswith("\n")]
    except OSError:
        return []


index, since = 0, time.time()
while True:
    now = time.time()
    last = (lines(scheduler) or [{}])[-1]
    serving = [row["origin"] for row in last.get("workers", []) if row["serves"]]
    disk, danger = {}, []
    for origin in os.listdir(origins):
        host, _ = read(f"{origins}/{origin}/host.json")
        memory, age = read(f"{origins}/{origin}/memory.json")
        free = host.get("disk", {}).get("freeBytes")
        if origin in serving and free is not None:
            disk[origin] = round(free / 1e9, 1)
        if age is not None and age < 180 and memory.get("level") == "danger":
            danger.append(origin)
    excluded = sorted({origin for origin, free in disk.items() if free < 9} | (set(danger) - {hub}))
    write(width_file + ".allow", "".join(f"{origin}\n" for origin in serving if origin not in excluded and origin != hub) if excluded else "")
    hub_free = round(shutil.disk_usage("/System/Volumes/Data").free / 2**30, 1)
    paused = hub in danger or hub_free < 28
    window = [row for row in lines(results) if row.get("kind") == "remote" and time.mktime(time.strptime(row["at"][:19], "%Y-%m-%dT%H:%M:%S")) - time.timezone > since]
    refused = sum(row["answer"] != "verdict" for row in window)
    share = refused / len(window) if window else 0
    if now - since >= step_seconds:
        if window and share < 1 / 3 and not danger and index + 1 < len(steps):
            index += 1
        elif share > 1 / 2 and index > 0:
            index -= 1
        since = now
    hold, _ = read(width_file + ".hold")
    width = 0 if paused else hold if isinstance(hold, int) else steps[index]
    write(width_file, f"{width}\n")
    row = {"at": time.strftime("%Y-%m-%dT%H:%M:%S"), "width": width, "answers": len(window), "refused": refused, "serving": len(serving), "executing": last.get("executing"), "queued": last.get("queued"), "danger": danger, "excluded": excluded, "hubFreeGiB": hub_free, "disk": disk}
    with open(samples, "a", encoding="utf-8") as file:
        file.write(json.dumps(row) + "\n")
    time.sleep(30)

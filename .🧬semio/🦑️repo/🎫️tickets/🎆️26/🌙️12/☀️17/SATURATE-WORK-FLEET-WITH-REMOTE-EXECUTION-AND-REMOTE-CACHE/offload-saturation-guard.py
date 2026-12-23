"""Stops the baseline load (width 0) while a worker that runs a fleet job is at memory level `danger`, its daemon stopped writing its activity record, or a release-wave worker has less than 19 GB of disk free.

Usage: python3 offload-saturation-guard.py <width-file> <log.jsonl> [--once]
"""

import glob
import json
import os
import sys
import time
from datetime import datetime, timezone

width, log, once = sys.argv[1], sys.argv[2], "--once" in sys.argv
origins = "/Users/Shared/semio-store/v1/origins"
floors = {"g1-m14": 19_000_000_000, "g1-m20": 19_000_000_000}


def read(path):
    try:
        with open(path, encoding="utf-8") as file:
            return json.load(file), time.time() - os.path.getmtime(path)
    except (OSError, ValueError):
        return {}, None


while True:
    found = []
    for directory in sorted(glob.glob(f"{origins}/*")):
        origin = os.path.basename(directory)
        memory, age = read(f"{directory}/memory.json")
        if age is None or age > 600:
            continue
        grants, _ = read(f"{directory}/grants.json")
        busy = any(row.get("operation") == "remote-execution" for row in grants.get("top", []))
        _, activity = read(f"{directory}/activity.json")
        level = memory.get("level")
        if level == "danger" or (activity or 0) > 900:
            found.append({"origin": origin, "level": level, "activityAgeSeconds": None if activity is None else round(activity), "fleetJob": busy})
    low = []
    for origin, floor in floors.items():
        host, _ = read(f"{origins}/{origin}/host.json")
        memory, _ = read(f"{origins}/{origin}/memory.json")
        swap = memory.get("host", {}).get("swapVolumeFreeMegabytes")
        readings = [value for value in (host.get("disk", {}).get("freeBytes"), None if swap is None else swap * 1048576) if value is not None]
        if readings and min(readings) < floor:
            low.append({"origin": origin, "freeBytes": min(readings)})
    stop = bool(low) or any(row["fleetJob"] for row in found)
    if stop:
        with open(width, "w", encoding="utf-8") as file:
            file.write("0\n")
    if found or low or once:
        line = json.dumps({"at": datetime.now(timezone.utc).isoformat(), "stopped": stop, "workers": found, "lowDisk": low})
        with open(log, "a", encoding="utf-8") as file:
            file.write(line + "\n")
        if once:
            print(line)
    if once:
        break
    time.sleep(15)

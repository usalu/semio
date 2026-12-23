"""📈️ Writes one line a minute on the hub's cache server: process, footprint (as top reports memory), resident size, requests of its last load profile, open connections, whether a landing runs, and the memory the machine has available. Prints a WARN line when the footprint passes 5 GB, less than 8 GB are available, the guard is in danger or the disk is below 26 GiB. Run from the checkout root: python3 -I -u <this file> <log>"""
import json
import os
import re
import subprocess
import sys
import time


def run(*command):
    return subprocess.run(command, capture_output=True, text=True, timeout=60).stdout


def megabytes(text):
    found = re.match(r"([\d.]+)([KMG])", text)
    return int(float(found[1]) * {"K": 1 / 1024, "M": 1, "G": 1024}[found[2]]) if found else None


warned = set()
while True:
    rows = [line.split(None, 2) for line in run("ps", "-axww", "-o", "pid=,rss=,command=").splitlines()]
    servers = [(int(row[1]) // 1024, row[0]) for row in rows if len(row) == 3 and re.search(r"ts cache( |$)", row[2]) and "grep" not in row[2]]
    landing = any(len(row) == 3 and "repo land /" in row[2] and "shell-snapshots" not in row[2] for row in rows)
    resident, pid = max(servers) if servers else (None, None)
    footprint = connections = requests = None
    if pid:
        footprint = megabytes((run("top", "-l", "1", "-pid", pid, "-stats", "mem").strip().splitlines() or [""])[-1].strip())
        connections = sum("ESTABLISHED" in line for line in run("lsof", "-nP", "-a", "-p", pid, "-iTCP").splitlines())
    try:
        with open(".cache/f/sidecars/build-cache.log", "rb") as handle:
            handle.seek(max(0, os.path.getsize(handle.name) - 200000))
            found = re.findall(rb"load profile of 60 s: (\d+) request", handle.read())
            requests = int(found[-1]) if found else None
    except OSError:
        pass
    with open("/Users/Shared/semio-store/v1/origins/g1-server/memory.json", encoding="utf-8") as handle:
        state = json.load(handle)
    available, level = state["host"]["availableMegabytes"], state["level"]
    disk = os.statvfs("/private/tmp")
    free = disk.f_bavail * disk.f_frsize // 2**30
    with open(sys.argv[1], "a", encoding="utf-8") as handle:
        handle.write(f"{time.strftime('%H:%M:%S')} pid={pid} footprintMB={footprint} residentMB={resident} requestsPerMinute={requests} connections={connections} landing={int(landing)} availableMB={available} guard={level} diskGiB={free}\n")
    found = {name for name, hit in (("footprint over 5 GB", (footprint or 0) > 5120), ("under 8 GB available", available < 8192), ("guard danger", level == "danger"), ("disk under 26 GiB", free < 26)) if hit}
    for name in found - warned:
        print(time.strftime("%H:%M:%S"), "WARN", name, f"footprint {footprint} MB, available {available} MB, landing {int(landing)}", flush=True)
    warned = found
    time.sleep(60)

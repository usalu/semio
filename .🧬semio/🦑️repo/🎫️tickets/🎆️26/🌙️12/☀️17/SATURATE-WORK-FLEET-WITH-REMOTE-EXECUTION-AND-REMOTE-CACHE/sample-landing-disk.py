"""📉️ Samples the hub's free disk while landings run, to find the peak one needs. Every half minute it records free space, swap and whether a landing runs; every five minutes of a landing it sizes, at background priority, only what was made since that landing began. Usage: python3 sample-landing-disk.py <output.jsonl> [hours]"""
import json
import os
import re
import subprocess
import sys
import tempfile
import time

OUTPUT, HOURS = sys.argv[1], float(sys.argv[2]) if len(sys.argv) > 2 else 12.0
ROOTS = [os.path.expanduser("~/.l/3f08"), tempfile.gettempdir(), "/private/tmp", os.path.expanduser("~/.local/share/semio/cache-hits")]


def run(*command):
    return subprocess.run(command, capture_output=True, text=True, errors="replace").stdout


def landing():
    for line in run("ps", "-axo", "pid=,command=").splitlines():
        if re.search(r"(^|/| )repo land( +/| +\.| *$| +batch)", line) and "shell-snapshots" not in line:
            return line.split(None, 1)[0]
    return None


def began(pid):
    """The second a process started, from its elapsed time."""
    elapsed, seconds = run("ps", "-o", "etime=", "-p", pid).strip().replace("-", ":").split(":"), 0
    for part, unit in zip(reversed(elapsed), (1, 60, 3600, 86400)):
        seconds += int(part or 0) * unit
    return time.time() - seconds


def made_since(start):
    rows = []
    for root in ROOTS:
        try:
            entries = list(os.scandir(root))
        except OSError:
            continue
        for entry in entries:
            try:
                stat = entry.stat(follow_symlinks=False)
            except OSError:
                continue
            if getattr(stat, "st_birthtime", stat.st_mtime) >= start or entry.name.startswith("warm-"):
                size = run("taskpolicy", "-b", "du", "-skx", entry.path).split()
                if size and int(size[0]) > 102400:
                    rows.append([entry.path, round(int(size[0]) / 1048576, 2)])
    return sorted(rows, key=lambda row: -row[1])[:15]


end, current, started, sized = time.time() + HOURS * 3600, None, 0.0, 0.0
with open(OUTPUT, "a", encoding="utf8") as log:
    while time.time() < end:
        pid, now, disk = landing(), time.time(), os.statvfs("/System/Volumes/Data")
        if pid != current:
            current, started, sized = pid, began(pid) if pid else now, 0.0
        row = {"at": time.strftime("%Y-%m-%d %H:%M:%S"), "freeGiB": round(disk.f_bavail * disk.f_frsize / 2**30, 2), "swap": run("sysctl", "-n", "vm.swapusage").split()[5:6], "landing": pid}
        if pid and now - sized >= 300:
            sized, row["madeGiB"] = now, made_since(started)
        log.write(json.dumps(row, ensure_ascii=False) + "\n")
        log.flush()
        time.sleep(30)

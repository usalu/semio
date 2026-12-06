"""⏳️ Waits up to argv[1] minutes (default 480) for the first fleet change only someone at the machines can cause: g1-m09 publishing a fresh memory.json, g1-m11 or g1-m01 no longer reporting a runaway fseventsd, or (with --spotlight) the coordinator's Spotlight store below 4 GB; prints what changed and exits."""
import json, os, subprocess, sys, time

O = "/Users/Shared/semio-store/v1/origins"


def fresh(origin):
    path = f"{O}/{origin}/memory.json"
    return os.path.exists(path) and time.time() - os.stat(path).st_mtime < 300


def runaway(origin):
    try:
        return any(d["name"] == "fseventsd" for d in json.load(open(f"{O}/{origin}/memory.json")).get("daemons", []))
    except Exception:
        return True


def spotlight_megabytes():
    text = subprocess.run(["/usr/bin/top", "-l", "1", "-o", "mem", "-n", "40", "-stats", "pid,mem,command"], capture_output=True, text=True).stdout
    for line in text.splitlines():
        parts = line.split()
        if len(parts) >= 3 and parts[2] == "mds_stores":
            value, unit = float(parts[1].rstrip("+-")[:-1]), parts[1].rstrip("+-")[-1]
            return value * {"K": 1 / 1024, "M": 1, "G": 1024, "T": 1048576}.get(unit, 1)
    return 0


for minute in range(int(sys.argv[1]) if len(sys.argv) > 1 and sys.argv[1].isdigit() else 480):
    changes = [f"{o} publishes again" for o in ("g1-m09",) if fresh(o)]
    changes += [f"{o} fseventsd no longer runaway" for o in ("g1-m11", "g1-m01") if fresh(o) and not runaway(o)]
    if "--spotlight" in sys.argv and spotlight_megabytes() < 4096:
        changes.append("coordinator Spotlight below 4 GB")
    if changes:
        print(time.strftime("%H:%M:%S"), "; ".join(changes))
        sys.exit(0)
    time.sleep(60)
print(time.strftime("%H:%M:%S"), "no change")

"""♻️ Removes the unit folders of one lane that a running build replaced, from a list fixed beforehand.
usage: superseded-units.py list <lane> <build start as epoch seconds> <list.json>
       superseded-units.py remove <list.json> <count>"""
import collections, fcntl, json, os, re, shutil, stat, subprocess, sys

BASES = ("prototype/build", "wasm32-wasip2/prototype/build")


def output(*command):
    return subprocess.run(command, capture_output=True, text=True, errors="replace").stdout


def in_use():
    return output("ps", "-axww", "-o", "command") + output("lsof", "-n", "-Fn", "-c", "rustc", "-c", "cargo")


def folders(lane, base, crate):
    return [f"{lane}/{base}/{crate}/{name}" for name in os.listdir(f"{lane}/{base}/{crate}")]


def compiled(path):
    try:
        return any(re.match(r"(lib|bin|build-script|run-build-script)-", name) and not name.endswith(".json") for name in os.listdir(f"{path}/fingerprint")) and any(not name.endswith(".d") for name in os.listdir(f"{path}/out"))
    except OSError:
        return False


def refusal(lane, start, path, used):
    parts = os.path.relpath(path, lane).split(os.sep)
    if os.path.realpath(path) != path or os.path.realpath(lane) != lane or not stat.S_ISDIR(os.lstat(path).st_mode):
        return "not a real folder of the lane"
    if "/".join(parts[:-2]) not in BASES or not re.fullmatch(r"[0-9a-f]{16}", parts[-1]):
        return "not a direct unit folder"
    if os.stat(path).st_birthtime >= start:
        return "new"
    rows = folders(lane, "/".join(parts[:-2]), parts[-2])
    newer = [row for row in rows if os.stat(row).st_birthtime >= start]
    if not newer:
        return "no newer folder"
    for root, names, files in os.walk(path):
        if any(os.lstat(f"{root}/{name}").st_mtime >= start for name in names + files):
            return "touched since the start"
    return "in use" if path in used else None


def size(path):
    return sum(os.lstat(f"{root}/{name}").st_blocks * 512 for root, _, files in os.walk(path) for name in files)


def write_list(lane, start, target):
    used, rows, kept = in_use(), [], collections.Counter()
    for base in BASES:
        for crate in os.listdir(f"{lane}/{base}"):
            paths = folders(lane, base, crate)
            newer = [path for path in paths if os.stat(path).st_birthtime >= start]
            for path in sorted(set(paths) - set(newer)):
                reason = refusal(lane, start, path, used) or ("fewer newer folders" if len(paths) - len(newer) > len(newer) else None)
                if reason: kept[reason] += 1
                else: rows.append({"path": path, "bytes": size(path)})
    with open(target, "x") as file:
        json.dump({"lane": lane, "start": start, "rows": rows}, file)
    print(json.dumps({"listed": len(rows), "kept": kept, "withLock": sum(os.path.exists(f"{row['path']}/.lock") for row in rows)}))


def remove(source, count):
    data, used, removed, freed, skipped = json.load(open(source)), in_use(), 0, 0, collections.Counter()
    lane, start = data["lane"], data["start"]
    present = [row for row in data["rows"] if os.path.isdir(row["path"])]
    ready = {row["path"]: all(compiled(path) for path in folders(lane, os.path.relpath(os.path.dirname(os.path.dirname(row["path"])), lane), os.path.basename(os.path.dirname(row["path"]))) if os.stat(path).st_birthtime >= start) for row in present}
    before = os.statvfs(lane)
    for row in sorted(present, key=lambda row: (not ready[row["path"]], -row["bytes"])):
        if removed >= count: break
        path = row["path"]
        reason = refusal(lane, start, path, used)
        if reason:
            skipped[reason] += 1
            continue
        lock = None
        if os.path.exists(f"{path}/.lock"):
            lock = open(f"{path}/.lock", "r+")
            try: fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except OSError:
                skipped["locked"] += 1
                lock.close()
                continue
        shutil.rmtree(path)
        if lock: lock.close()
        removed += 1
        freed += row["bytes"]
    after = os.statvfs(lane)
    print(json.dumps({"removed": removed, "listedMiB": round(freed / 2**20), "skipped": skipped, "left": len(present) - removed, "readyBefore": sum(ready.values()), "imageFreeMiBBefore": before.f_bavail * before.f_frsize // 2**20, "imageFreeMiB": after.f_bavail * after.f_frsize // 2**20}))


if sys.argv[1] == "list": write_list(sys.argv[2], float(sys.argv[3]), sys.argv[4])
else: remove(sys.argv[2], int(sys.argv[3]))

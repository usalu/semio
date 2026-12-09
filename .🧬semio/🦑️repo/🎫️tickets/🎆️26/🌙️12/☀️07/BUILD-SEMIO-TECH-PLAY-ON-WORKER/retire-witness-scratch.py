import json
import os
import re
import stat
import subprocess
import sys
import time

root = os.path.realpath("/var/folders/gd/byw98s3s0p95zhdpzyv769740000gn/T")
ticket = os.path.dirname(os.path.abspath(__file__))
record = os.path.join(ticket, "🗑️generated", "witness-candidates.json")
pattern = re.compile(r"semio-witness-[A-Za-z0-9]{6}\Z")
uid = os.getuid()
root_stat = os.stat(root)

def identity(row):
    return [row.st_dev, row.st_ino, row.st_mode, row.st_uid, row.st_nlink, row.st_size, row.st_mtime_ns, row.st_ctime_ns]

def observe(name, cutoff):
    if not pattern.fullmatch(name):
        return None
    directory = os.path.join(root, name)
    try:
        d = os.lstat(directory)
        if not stat.S_ISDIR(d.st_mode) or stat.S_IMODE(d.st_mode) != 0o700 or d.st_uid != uid or d.st_dev != root_stat.st_dev:
            return None
        if os.listdir(directory) != ["strings.bin"]:
            return None
        f = os.lstat(os.path.join(directory, "strings.bin"))
        if not stat.S_ISREG(f.st_mode) or f.st_uid != uid or f.st_dev != d.st_dev or f.st_nlink != 1:
            return None
        if max(d.st_mtime, d.st_ctime, f.st_mtime, f.st_ctime) > cutoff:
            return None
        return {"name": name, "directory": identity(d), "file": identity(f), "allocated": f.st_blocks * 512}
    except FileNotFoundError:
        return None

def holders(path):
    result = subprocess.run(["/usr/sbin/lsof", "-nP", "-Fpn"], capture_output=True, text=True)
    if result.returncode != 0 or result.stderr.strip():
        raise RuntimeError("lsof census failed: " + result.stderr[:1000])
    return [line[1:] for line in result.stdout.splitlines() if line.startswith("n")]

def occupied(paths, directory):
    return any(path == directory or path.startswith(directory + "/") for path in paths)

if len(sys.argv) != 2 or sys.argv[1] not in ("dry-run", "retire"):
    raise SystemExit("use dry-run or retire")
if sys.platform != "darwin" or not stat.S_ISDIR(root_stat.st_mode):
    raise SystemExit("Darwin temporary directory required")

if sys.argv[1] == "dry-run":
    cutoff = time.time() - 3600
    opened = holders(root)
    rows = []
    for name in sorted(os.listdir(root)):
        if not pattern.fullmatch(name):
            continue
        row = observe(name, cutoff)
        if row and not occupied(opened, os.path.join(root, name)):
            rows.append(row)
    if len(rows) > 500:
        raise RuntimeError("Candidate count exceeds bound")
    os.makedirs(os.path.dirname(record), exist_ok=True)
    with open(record, "x", encoding="utf-8") as file:
        json.dump({"version": 1, "root": root, "cutoff": cutoff, "rows": rows}, file)
    print(json.dumps({"mode": "dry-run", "count": len(rows), "allocatedBytes": sum(row["allocated"] for row in rows), "openWitnessPaths": [p for p in opened if "/semio-witness-" in p]}))
else:
    with open(record, encoding="utf-8") as file:
        data = json.load(file)
    rows, cutoff = data["rows"], data["cutoff"]
    if data["version"] != 1 or data["root"] != root or len(rows) > 500 or cutoff > time.time() - 3600:
        raise RuntimeError("Original bounded dry-run required")
    before = os.statvfs(root).f_bavail * os.statvfs(root).f_frsize
    retired = 0
    skipped = []
    for row in rows:
        name = row["name"]
        current = observe(name, cutoff)
        if current != row:
            skipped.append([name, "changed"])
            continue
        directory = os.path.join(root, name)
        if occupied(holders(directory), directory):
            skipped.append([name, "held"])
            continue
        if observe(name, cutoff) != row:
            skipped.append([name, "changed"])
            continue
        fd = os.open(directory, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
        try:
            if identity(os.fstat(fd)) != row["directory"] or identity(os.stat("strings.bin", dir_fd=fd, follow_symlinks=False)) != row["file"]:
                skipped.append([name, "changed"])
                continue
            os.unlink("strings.bin", dir_fd=fd)
        finally:
            os.close(fd)
        os.rmdir(directory)
        retired += 1
    after = os.statvfs(root).f_bavail * os.statvfs(root).f_frsize
    print(json.dumps({"mode": "retire", "retired": retired, "skipped": skipped, "hostFreeBefore": before, "hostFreeAfter": after, "delta": after - before}))

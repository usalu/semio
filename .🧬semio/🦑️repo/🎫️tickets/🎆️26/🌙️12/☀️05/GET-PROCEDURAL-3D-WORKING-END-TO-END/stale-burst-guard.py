"""🛡️ Restores bursts of HEAD-tracked files that the replica rewrote to older committed content.

A burst is at least MINIMUM files written within the same second whose live blob already exists in
the object store (committed before) yet differs from HEAD. Each restored file is backed up and logged.
@see ./📓️stale-revert-1149.md
"""
import datetime, os, shutil, subprocess, sys, time, collections

ROOT = os.path.expanduser("~/Documents/semio")
TICKET = os.path.dirname(os.path.abspath(__file__))
BACKUP = sys.argv[1]
MINIMUM = 5
INTERVAL = 120


def git(args, data=None):
    return subprocess.run(["git", "-C", ROOT, *args], input=data, capture_output=True).stdout


def sweep(since):
    rows = []
    for entry in git(["ls-tree", "-r", "-z", "--full-tree", "HEAD"]).split(b"\0"):
        if not entry:
            continue
        meta, path = entry.split(b"\t", 1)
        mode, kind, head = meta.split()
        if kind != b"blob" or mode == b"120000":
            continue
        path = path.decode()
        try:
            mtime = os.stat(os.path.join(ROOT, path)).st_mtime
        except FileNotFoundError:
            continue
        if mtime >= since:
            rows.append((head.decode(), path, int(mtime)))
    if not rows:
        return
    live = git(["hash-object", "--stdin-paths"], "\n".join(p for _, p, _ in rows).encode()).decode().split()
    kinds = git(["cat-file", "--batch-check=%(objecttype)"], "\n".join(live).encode()).decode().split("\n")
    stale = [(h, p, m) for (h, p, m), l, k in zip(rows, live, kinds) if l != h and k.strip() == "blob"]
    bursts = collections.Counter(m for _, _, m in stale)
    with open(os.path.join(TICKET, "stale-revert-1149-restored.txt"), "a") as log:
        for head, path, mtime in stale:
            if bursts[mtime] < MINIMUM:
                continue
            target = os.path.join(ROOT, path)
            shutil.copy2(target, os.path.join(BACKUP, f"{mtime}-{abs(hash(path))}"))
            with open(target, "wb") as file:
                file.write(git(["cat-file", "blob", head]))
            log.write(path + "\n")
            print(datetime.datetime.now().isoformat(timespec="seconds"), "restored", path, flush=True)


os.makedirs(BACKUP, exist_ok=True)
since = time.time() - INTERVAL
while True:
    started = time.time()
    sweep(since - 5)
    since = started
    time.sleep(INTERVAL)

"""Keeps the entries of compiled units while the installed cleanup takes entries with compressed objects for lost: copies every new entry aside and puts a deleted one back while the host store still has all its objects. Usage: keep-unit-entries.py <unit cache root>. End it once a `repo` binary that knows `.z` objects is installed."""
import json, os, shutil, sys, time
root = sys.argv[1]; aside = os.path.join(os.path.dirname(root), "unit-entries-aside"); store = os.path.expanduser("~/.cache/semio/cas/v1/o")
def have(digest): return any(os.path.exists(f"{store}/{digest[:2]}/{digest[2:]}{end}") for end in ("", ".z"))
def whole(path):
    try: entry = json.load(open(path, encoding="utf-8"))
    except (OSError, ValueError): return False
    return all(have(d) for d in [*(o["sha256"] for o in entry.get("outputs", [])), *(entry.get(k) for k in ("stdout", "stderr"))] if isinstance(d, str))
def files(base):
    for kind in ("e", "r"):
        for folder, _, names in os.walk(os.path.join(base, kind)):
            for name in names:
                if name.endswith(".json"): yield os.path.relpath(os.path.join(folder, name), base)
def place(source, target):
    os.makedirs(os.path.dirname(target), exist_ok=True); part = target + f".{os.getpid()}.part"
    shutil.copy2(source, part); os.replace(part, target)
total = 0
while os.path.isdir(root):
    live, kept = set(files(root)), set(files(aside)); back = 0
    for name in live - kept:
        try: place(os.path.join(root, name), os.path.join(aside, name))
        except OSError: pass
    for name in kept - live:
        path = os.path.join(aside, name)
        if whole(path): place(path, os.path.join(root, name)); back += 1
        else: os.unlink(path)
    total += back
    if back: print(time.strftime("%H:%M:%S"), "put back", back, "total", total, "entries", len(live) + back, flush=True)
    time.sleep(10)

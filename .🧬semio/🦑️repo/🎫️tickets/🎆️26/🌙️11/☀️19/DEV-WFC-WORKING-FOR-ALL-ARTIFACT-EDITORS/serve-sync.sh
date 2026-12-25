#!/bin/zsh
# 🔁️ Brings later corrections of the frozen test copy `tree2` into the serving copy: only files that changed in `tree2`, no links, nothing deleted.
# Usage: serve-sync.sh [serve2] [--dry-run|--init]
# The state of `tree2` last taken is kept beside the copy (<copy>-sync.json), so files the copy fetched on top (serve2-fetched.txt) stay
# until `tree2` itself changes them. --init records that state once, right after the copy was cloned.
export LC_ALL=en_US.UTF-8
python3 -I - "${0:A:h}/serve2-fetched.txt" "$HOME/.cache/semio-wfc" "$@" <<'PY'
import ctypes, json, os, sys
fetched, base, *options = sys.argv[1:]
name = next((o for o in options if not o.startswith("--")), "serve2")
if name != "serve2" or any(o not in ("serve2", "--dry-run", "--init") for o in options):
    sys.exit("usage: serve-sync.sh [serve2] [--dry-run|--init]")
source, copy, record = f"{base}/tree2", f"{base}/{name}", f"{base}/{name}-sync.json"
if not os.path.isdir(source) or not os.path.isdir(copy) or os.path.realpath(copy) != copy:
    sys.exit(f"refused: {source} or {copy} is missing or reached through a link")
libc = ctypes.CDLL(None, use_errno=True)
skip = {".cache", "target", "node_modules", ".git", "dist", "📤️dist"}
ours = set(open(fetched, encoding="utf-8").read().split("\n")) - {""}

def stamp(path):
    state = os.lstat(path)
    return [state.st_size, state.st_mtime_ns]

now = {}
for folder, folders, files in os.walk(source):
    folders[:] = [f for f in folders if f not in skip and not os.path.islink(os.path.join(folder, f))]
    for file in files:
        path = os.path.join(folder, file)
        if not os.path.islink(path):
            now[os.path.relpath(path, source)] = stamp(path)

if "--init" in options:
    taken = {p: s for p, s in now.items() if p in ours or (os.path.isfile(f"{copy}/{p}") and stamp(f"{copy}/{p}") == s)}
    json.dump(taken, open(record, "x", encoding="utf-8"), ensure_ascii=False)
    print(f"recorded {len(taken)} of {len(now)} files; the others are copied by the next sync")
    sys.exit()
if not os.path.isfile(record):
    sys.exit(f"refused: {record} is missing (run --init right after cloning)")
taken = json.load(open(record, encoding="utf-8"))
changed = [p for p, s in now.items() if taken.get(p) != s]
for path in changed:
    target = f"{copy}/{path}"
    parent = os.path.dirname(target)
    if not (os.path.realpath(parent) + "/").startswith(copy + "/") or os.path.islink(target):
        sys.exit(f"refused: {target} is reached through a link")
    print(("would copy " if "--dry-run" in options else "copy ") + path + (" (replaces a fetched file)" if path in ours else ""))
    if "--dry-run" in options:
        continue
    os.makedirs(parent, exist_ok=True)
    staged = f"{target}.sync-{os.getpid()}"
    if libc.clonefile(os.fsencode(f"{source}/{path}"), os.fsencode(staged), 1) != 0:
        sys.exit(f"could not clone {path}: {os.strerror(ctypes.get_errno())}")
    os.replace(staged, target)
    taken[path] = now[path]
gone = [p for p in taken if p not in now]
for path in gone[:20]:
    print("gone in tree2, kept in the copy:", path)
if "--dry-run" not in options:
    json.dump(taken, open(record, "w", encoding="utf-8"), ensure_ascii=False)
print(f"{len(changed)} changed, {len(gone)} gone in tree2")
PY

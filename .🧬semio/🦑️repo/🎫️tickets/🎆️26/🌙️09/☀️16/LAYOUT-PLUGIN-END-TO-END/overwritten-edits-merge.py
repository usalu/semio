"""🩹️ Read-only on the live tree: three-way merges every edit one origin published on 16 December 2026 and another origin replaced on top of it.
Base: the replacing version when Git held it before that day, theirs: the live file. Writes the merges to <out>. Usage: overwritten-edits-merge.py <origin> <out> <path-fragment>..."""
import glob, hashlib, json, os, subprocess, sys
S = "/Volumes/semio-store/v1"
origin, out, needles = sys.argv[1], sys.argv[2], sys.argv[3:]
raw = [n.encode() for n in needles]
versions = {}
for seg in glob.glob(S + "/origins/*/segments/[0-9]*.jsonl"):
    with open(seg, "rb") as f:
        for line in f:
            if any(n in line for n in raw):
                try: e = json.loads(line)
                except ValueError: continue
                if e.get("operation") == "put" and any(n in e.get("path", "") for n in needles): versions.setdefault(e["path"], []).append(e)
def key(e): a = e["hlc"].split("-", 2); return int(a[0]), int(a[1]), a[2]
def blob(sha):
    p = f"{S}/blobs/{sha[:2]}/{sha}"
    return p if os.path.isfile(p) else None
START, END = 1797458400000, 1797462000000
rows = []
for path, events in sorted(versions.items()):
    events.sort(key=key)
    mine = [e for e in events if key(e)[2] == origin and START <= key(e)[0] < END]
    if not mine or not os.path.isfile(path): continue
    m = mine[0]
    after = [e for e in events if e.get("base") == m["sha256"] and key(e)[2] != origin]
    if not after: continue
    b = after[0]["sha256"]
    revs = subprocess.run(["git", "log", "--format=%H", "--before=2026-12-16T12:00:00", "-3", "--", path], capture_output=True, text=True).stdout.split()
    in_git = any(hashlib.sha256(subprocess.run(["git", "show", f"{r}:{path}"], capture_output=True).stdout).hexdigest() == b for r in revs)
    live = open(path, "rb").read()
    if not in_git: rows.append(("base-not-in-git", path)); continue
    if not blob(m["sha256"]) or not blob(b): rows.append(("no-blob", path)); continue
    r = subprocess.run(["git", "merge-file", "-p", "--diff3", path, blob(b), blob(m["sha256"])], capture_output=True)
    if r.stdout == live: rows.append(("contained", path)); continue
    verdict = "whole" if hashlib.sha256(live).hexdigest() == b else "merged" if r.returncode == 0 else "conflict"
    target = os.path.join(out, verdict, path)
    os.makedirs(os.path.dirname(target), exist_ok=True)
    open(target, "wb").write(r.stdout)
    rows.append((verdict, path))
json.dump(rows, open(os.path.join(out, "rows.json"), "w"), ensure_ascii=False, indent=1)
import collections
print(collections.Counter(v for v, _ in rows))

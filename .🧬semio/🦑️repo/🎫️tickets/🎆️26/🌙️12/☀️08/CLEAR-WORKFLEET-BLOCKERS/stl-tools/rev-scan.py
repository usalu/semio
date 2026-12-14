#!/usr/bin/env python3
"""Flag historic reverts A->B->A on HEAD since a date; JSON with working-tree status. Read-only git."""
import subprocess, sys, json, os, urllib.parse
ROOT = "/Users/ueli/Documents/semio"
SINCE = sys.argv[1] if len(sys.argv) > 1 else "2026-12-09 00:00"
OUT = sys.argv[2] if len(sys.argv) > 2 else "rev-scan.json"
Z = "0" * 40
def git(*a):
    return subprocess.run(["git", "-c", "core.quotepath=false", *a], cwd=ROOT, capture_output=True, check=True).stdout
commits = git("rev-list", "--reverse", "HEAD").decode().split()
idx = {c: i for i, c in enumerate(commits)}
window = set(git("rev-list", "--since=" + SINCE, "HEAD").decode().split())
wpaths = set()
for c in window:
    for p in git("diff-tree", "-r", "--no-commit-id", "--no-renames", "--name-only", "-z", c).split(b"\0"):
        if p: wpaths.add(p.decode())
hist = {}
proc = subprocess.Popen(["git", "log", "--reverse", "--raw", "--no-renames", "--no-abbrev", "-z", "--format=C%x00%H", "HEAD"], cwd=ROOT, stdout=subprocess.PIPE)
buf = proc.stdout.read().split(b"\0")
cur = None; i = 0
while i < len(buf):
    p = buf[i]
    if p == b"C" or p == b"\nC":
        cur = buf[i + 1].decode().strip(); i += 2; continue
    if p.startswith(b":") or p.startswith(b"\n:"):
        meta = p.decode().split(); path = buf[i + 1].decode()
        if path in wpaths:
            hist.setdefault(path, []).append((idx[cur], meta[3] if meta[3] != Z else None))
        i += 2; continue
    i += 1
buf = None
out = []
for path, h in hist.items():
    flagged = []
    for k, (ci, new) in enumerate(h):
        if commits[ci] not in window or k < 2 or new is None: continue
        prev = h[k - 1][1]
        if new != prev and any(b == new for _, b in h[:k - 1]):
            flagged.append({"path": path, "commit": commits[ci][:11], "A": new, "B": prev})
    if not flagged: continue
    last = h[-1][1]
    fp = os.path.join(ROOT, urllib.parse.unquote(path))
    cur = subprocess.run(["git", "hash-object", fp], cwd=ROOT, capture_output=True).stdout.decode().strip() if os.path.isfile(fp) else None
    for r in flagged:
        r.update(head_blob=last, work_blob=cur, work_eq_A=cur == r["A"], head_eq_A=last == r["A"])
        out.append(r)
json.dump(out, open(OUT, "w"), ensure_ascii=False, indent=1)
print(len(out), "flagged;", sum(r["work_eq_A"] for r in out), "work==A", "windowpaths", len(wpaths))

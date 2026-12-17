#!/usr/bin/env python3
"""🔀 Merge displaced newer-code files back: 3-way (HEAD base, lost local, live store). Usage: arev33-merge-back.py [--dry-run]"""
import os, re, subprocess, sys, tempfile, json, tarfile
REPO = "/home/deck/semio"
LOST = REPO + "/.cache/f/lost"
T = os.path.dirname(os.path.abspath(__file__))
CONF = T + "/🗑️generated/arev33-conflicts"
BATCHES = ["newer-code-20261215125917473", "newer-code-20261215131122438", "newer-code-20261215141053267"]
dry = "--dry-run" in sys.argv
stage2 = "--stage2" in sys.argv
TAR = "/home/deck/afr15-local-backup-2026-12-15.tar"
_tar = None; _tm = None
def tarbase(p):
    global _tar, _tm
    if _tar is None:
        _tar = tarfile.open(TAR); _tm = {m.name: m for m in _tar.getmembers() if m.isfile()}
    m = _tm.get(p)
    return _tar.extractfile(m).read() if m else None

def tok(b):
    return re.sub(rb"([;{},])", rb"\1\n", b.replace(b"\n", b"\x01")).replace(b"\x01", b"\x01\n")

def untok(b):
    return b.replace(b"\n", b"").replace(b"\x01", b"\n")

def tmerge(scratch, cur, B, L):
    if any(b"\x01" in x for x in (cur, B, L)): return None
    fs = []
    for n, d in (("F", cur), ("B", B), ("L", L)):
        q = os.path.join(scratch, n + ".t")
        with open(q, "wb") as h: h.write(tok(d))
        fs.append(q)
    r = subprocess.run(["git", "merge-file", "-p", *fs], capture_output=True)
    return (r.returncode == 0, untok(r.stdout))
files = {}
only = set(open(T + "/arev33-stage1-conflicts.txt").read().split("\n")) if stage2 else None
for b in BATCHES:
    root = f"{LOST}/{b}"
    for d, _, fs in os.walk(root):
        for f in fs:
            p = os.path.relpath(os.path.join(d, f), root)
            if only is not None and p not in only: continue
            files.setdefault(p, []).append(b)

def rd(p):
    try:
        with open(p, "rb") as h: return h.read()
    except FileNotFoundError: return None

def base(p):
    r = subprocess.run(["git", "-c", "core.quotepath=off", "show", "HEAD:" + p], cwd=REPO, capture_output=True)
    return r.stdout if r.returncode == 0 else b""

def write(p, data):
    full = f"{REPO}/{p}"
    os.makedirs(os.path.dirname(full), exist_ok=True)
    tmp = full + ".arev33.tmp"
    with open(tmp, "wb") as h: h.write(data)
    os.replace(tmp, full)

stats = {"unchanged": 0, "took-local": 0, "kept-remote": 0, "merged": 0, "conflicts": 0}
log = []; conflicts = []
scratch = tempfile.mkdtemp(prefix="arev33-", dir=os.environ.get("TMPDIR", "/tmp/claude-1000/-home-deck-semio/efe55718-9fec-43ec-acef-e8137d998426/scratchpad"))
for p in sorted(files):
    B = base(p); F = rd(f"{REPO}/{p}"); cur = F; outcome = "unchanged"
    bs = files[p]
    if rd(f"{LOST}/{bs[-1]}/{p}") == F: bs = []
    for b in bs:
        L = rd(f"{LOST}/{b}/{p}")
        if cur == L: continue
        if outcome == "conflicts": pass
        if cur is None:
            if L == B: outcome = "kept-remote" if outcome == "unchanged" else outcome; continue
            outcome = "conflicts"; conflicts.append((p, L)); continue
        if cur == B: cur = L; outcome = "conflicts" if outcome == "conflicts" else "took-local"; continue
        if L == B: outcome = "kept-remote" if outcome == "unchanged" else outcome; continue
        fa, fb, fc = (os.path.join(scratch, n) for n in ("F", "B", "L"))
        for n, d in ((fa, cur), (fb, B), (fc, L)):
            with open(n, "wb") as h: h.write(d)
        if b"\0" in cur or b"\0" in L:
            outcome = "conflicts"; conflicts.append((p, None)); continue
        r = None
        if stage2:
            assert untok(tok(cur)) == cur and untok(tok(L)) == L
            tconf = b""
            for cand in (tarbase(p), B):
                if cand is None: continue
                t = tmerge(scratch, cur, cand, L)
                if t and t[0]: r = subprocess.CompletedProcess([], 0, t[1]); break
                if t and not tconf: tconf = t[1]
            if r is None: r = subprocess.CompletedProcess([], 1, tconf)
        else:
            r = subprocess.run(["git", "merge-file", "-p", fa, fb, fc], capture_output=True)
        if r.returncode == 0: cur = r.stdout; outcome = "conflicts" if outcome == "conflicts" else "merged"
        else:
            outcome = "conflicts"; conflicts.append((p, r.stdout)); continue
    if stage2 and outcome == "merged" and cur is not None:
        from collections import Counter
        lt = Counter(tok(rd(f"{LOST}/{files[p][-1]}/{p}"))[:].split(b"\n")); lt.subtract(Counter(tok(cur).split(b"\n")))
        hb = set(tok(B).split(b'\n')); lost_tok = sum(v for k, v in lt.items() if v > 0 and k not in hb); 
        if lost_tok: outcome = "merged"; log.append((p + f"  [local tokens (new vs HEAD) absent from result: {lost_tok}]", "check"))
    stats[outcome if outcome in stats else "unchanged"] += 1
    log.append((p, outcome))
    if cur != F and cur is not None and not dry:
        write(p, cur)
    if outcome == "conflicts" and not dry:
        data = [c for c in conflicts if c[0] == p][-1][1]
        if data is not None:
            os.makedirs(CONF, exist_ok=True)
            with open(f"{CONF}/{p.replace('/', '__')}.merge", "wb") as h: h.write(data)
print(json.dumps({"dry": dry, "total": len(files), **stats}))
for p, o in log:
    if o != "unchanged": print(o, p)

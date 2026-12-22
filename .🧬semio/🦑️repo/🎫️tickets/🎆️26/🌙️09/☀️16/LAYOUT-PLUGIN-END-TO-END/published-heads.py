"""🧮️ Read-only fold of snapshot and journals: newest published event per path of the four areas, compared with the local bytes and Git HEAD."""
import json, mmap, os, glob, hashlib, subprocess, re
S = "/Volumes/semio-store/v1"
AREAS = ["🧰️framework/🔨️modules/🔲️pixels/", "✏️s/🔌️plugins/📏️layout/", "🌎️hub/🧩️compositions/📏️layout/", "🌎️hub/Cargo.toml"]
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "🗑️generated/publish")
os.makedirs(OUT, exist_ok=True)
def mine(p): return any(p == a or (a.endswith("/") and p.startswith(a)) for a in AREAS)
def key(h): a = h.split("-", 2); return (int(a[0]), int(a[1]), a[2])
heads, history = {}, {}
def take(path, e):
    history.setdefault(path, {})[e["hlc"]] = e
    if path not in heads or key(e["hlc"]) > key(heads[path]["hlc"]): heads[path] = e
snap = sorted(glob.glob(S + "/snapshots/*/*.json"), key=lambda f: key(os.path.basename(f)[:-5]))[-1]
with open(snap, "rb") as f:
    m = mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ)
    for a in AREAS:
        pat = re.compile(b'"(' + re.escape(a.encode()) + (rb'(?:[^"\\]|\\.)*' if a.endswith("/") else b"") + rb')":(\{[^{}]*\})')
        for hit in pat.finditer(m): take(hit[1].decode(), json.loads(hit[2]))
needles = [a.encode() for a in AREAS]
for seg in glob.glob(S + "/origins/*/segments/[0-9]*.jsonl"):
    for line in open(seg, "rb"):
        if any(n in line for n in needles):
            try: e = json.loads(line)
            except ValueError: continue
            if mine(e.get("path", "")): take(e["path"], e)
def sha(p):
    try: return hashlib.sha256(open(p, "rb").read()).hexdigest()
    except OSError: return None
env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
def git(*a): return subprocess.run(["git", "-c", "core.quotepath=off", *a], capture_output=True, env=env).stdout
status = {l[3:]: l[:2] for l in git("status", "--porcelain=v1", "-z", "-uall", "--no-renames", "--", *[a.rstrip("/") for a in AREAS]).decode().split("\0") if l}
rows = []
for p in sorted(set(status) | set(heads)):
    local, h = sha(p), heads.get(p)
    pub = h.get("sha256") if h and h["operation"] == "put" else None
    if local == pub and p in heads: continue
    if p not in status and h and h["operation"] != "put" and local is None: continue
    head = git("show", "HEAD:" + p) if p in status and status[p] != "??" else None
    headsha = hashlib.sha256(head).hexdigest() if head is not None else (local if p not in status else None)
    seen = [v.get("sha256") for _, v in sorted(history.get(p, {}).items(), key=lambda kv: key(kv[0]))]
    rows.append({"path": p, "git": status.get(p), "local": local, "mtime": int(os.lstat(p).st_mtime * 1000) if local else None, "pub": pub, "op": h and h["operation"], "hlc": h and h["hlc"], "base": h and h.get("base"), "headsha": headsha, "localWasPublished": local in seen, "history": [(k, v.get("sha256"), v.get("base")) for k, v in sorted(history.get(p, {}).items(), key=lambda kv: key(kv[0]))][-6:]})
json.dump({"snapshot": snap, "status": status, "heads": len(heads), "rows": rows}, open(OUT + "/heads.json", "w"), ensure_ascii=False, indent=1)
print(snap, len(heads), "heads;", len(status), "git-different;", len(rows), "local != published")

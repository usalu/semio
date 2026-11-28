import json, os, re, sys, glob, collections
ROOT = "/Users/ueli/Documents/semio"
STORE = "/Users/Shared/semio-store/v1/origins"
GAP_MS = int(sys.argv[1]) if len(sys.argv) > 1 else 120000
SKIP = {"target", "node_modules", ".cache", ".git", "🗑️generated"}
index = {}
deps = {}
for top in ("✏️s", "🧰️framework"):
    for d, dirs, files in os.walk(os.path.join(ROOT, top)):
        dirs[:] = [x for x in dirs if x not in SKIP]
        if "Cargo.toml" in files:
            text = open(os.path.join(d, "Cargo.toml"), errors="replace").read()
            p = None; names = set(); sec = ""
            for raw in text.split("\n"):
                line = raw.strip()
                h = re.match(r"^\[([^\]]+)\]$", line)
                if h:
                    sec = h.group(1).strip()
                    n = re.match(r"^(?:target\.[^\]]+\.)?(?:dev-|build-)?dependencies\.([A-Za-z0-9_-]+)$", sec)
                    if n: names.add(n.group(1))
                    continue
                if sec == "package" and p is None:
                    m = re.match(r'^name\s*=\s*"([^"]+)"', line)
                    if m: p = m.group(1)
                elif re.match(r"^(?:target\.[^\]]+\.)?(?:dev-|build-)?dependencies$", sec):
                    m = re.match(r"^([A-Za-z0-9_-]+)(?:\.[A-Za-z]+)?\s*=", line)
                    if m: names.add(m.group(1))
                    r = re.search(r'package\s*=\s*"([^"]+)"', line)
                    if r: names.add(r.group(1))
            if not p:
                continue
            rel = os.path.relpath(d, ROOT)
            index[rel] = p
            deps[p] = names
rev = collections.defaultdict(set)
for c, ns in deps.items():
    for n in ns:
        rev[n].add(c)
def dependents(c):
    seen, q = set(), [c]
    while q:
        x = q.pop()
        for u in rev.get(x, ()):
            if u not in seen:
                seen.add(u); q.append(u)
    return seen
dep_count = {c: len(dependents(c)) for c in deps}
def crate_of(path):
    d = os.path.dirname(path)
    while d:
        if d in index:
            return index[d]
        d = os.path.dirname(d)
    return None
events = []
for origin in sorted(os.listdir(STORE)):
    for seg in sorted(glob.glob(os.path.join(STORE, origin, "segments", "*.jsonl"))):
        for line in open(seg, errors="replace"):
            try:
                r = json.loads(line)
            except Exception:
                continue
            p = r.get("path", "")
            if not (p.endswith(".rs") or p.endswith("Cargo.toml")):
                continue
            ms = int(r["hlc"].split("-")[0])
            events.append((origin, ms, p, r.get("operation")))
events.sort(key=lambda e: (e[0], e[1]))
bursts = []
cur = None
for e in events:
    if cur and cur[0] == e[0] and e[1] - cur[2] <= GAP_MS:
        cur[2] = e[1]; cur[3].append(e)
    else:
        cur = [e[0], e[1], e[1], [e]]; bursts.append(cur)
def cls(b):
    files = {x[2] for x in b[3]}
    crates = {crate_of(f) for f in files} - {None}
    fw = {c for c in crates if any(d.startswith("🧰️framework") for d, n in index.items() if n == c)}
    shared = {c for c in crates if dep_count.get(c, 0) >= 3}
    return files, crates, fw, shared
out = collections.Counter()
rows = []
for b in bursts:
    files, crates, fw, shared = cls(b)
    kind = "1file" if len(files) == 1 else ("multi-file/1-crate" if len(crates) <= 1 else "multi-crate")
    out[kind] += 1
    if shared:
        out["touches-shared(>=3 dependents)/" + kind] += 1
    if len(files) > 1 and shared:
        rows.append((b[0], b[1], len(files), len(crates), sorted(shared)[:3], max(dep_count[c] for c in shared)))
print("crates", len(index), "events", len(events), "bursts", len(bursts), "gap_ms", GAP_MS)
print("time range ms", min(e[1] for e in events) if events else None, max(e[1] for e in events) if events else None)
for k in sorted(out): print(f"{k}: {out[k]}")
print("multi-file bursts touching a crate with >=3 dependents (origin, ms, files, crates, shared sample, max dependents):")
for r in rows[:25]: print(r)
print("dependents distribution: crates with >=3:", sum(1 for c in dep_count if dep_count[c] >= 3), ">=10:", sum(1 for c in dep_count if dep_count[c] >= 10), ">=50:", sum(1 for c in dep_count if dep_count[c] >= 50))
direct = {c: len(rev.get(c, ())) for c in deps}
import bisect
vals = sorted(direct.values())
print("direct dependents quantiles:", {q: vals[int(len(vals)*q)-1] for q in (0.5,0.75,0.9,0.95,0.99)}, "max", vals[-1])
for t in (5,10,20,50,100):
    print("crates with >=%d direct dependents:" % t, sum(1 for v in vals if v >= t))
top = sorted(direct.items(), key=lambda kv: -kv[1])[:12]
print("top direct:", top)
fwcrates = [n for d, n in index.items() if d.startswith("🧰️framework")]
print("framework crates:", len(fwcrates), "with >=10 direct:", sum(1 for n in fwcrates if direct.get(n,0) >= 10))
# bursts touching crates with >=T direct dependents, multi-file
for T in (10, 20):
    sh = 0; shm = 0
    for b in bursts:
        files, crates, fw, shared = cls(b)
        if any(direct.get(c,0) >= T for c in crates):
            sh += 1
            if len(files) > 1: shm += 1
    print("direct>=%d: bursts touching %d (multi-file %d) of %d" % (T, sh, shm, len(bursts)))

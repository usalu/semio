"""🧮️ How many landings of the last days touched files that a graph plan loads, against those that renewed the tools at all; counted on the rollback folders of the landings. Reads only."""
import collections, glob, json, os, re
R = os.path.expanduser("~/Documents/semio/"); B = R + "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"; H = os.path.expanduser("~/.local/share/semio/")
P = re.compile(r'(import|export)\s*(type\s*\{|type\s+\w)?[^;"\']*?["\'](\.[^"\']+)["\']'); D = re.compile(r'import\s*\(\s*["\'](\.[^"\']+)["\']')
def closure(entry, dynamic):
    seen = {entry}; q = collections.deque(seen)
    while q:
        p = q.popleft()
        if not p.endswith((".ts", ".mjs")): continue
        try: t = open(p, encoding="utf8").read()
        except OSError: continue
        names = [m.group(3) for m in P.finditer(t) if not m.group(2)] + ([m.group(1) for m in D.finditer(t)] if dynamic else [])
        for n in names:
            f = os.path.normpath(os.path.join(os.path.dirname(p), n))
            if f not in seen and os.path.exists(f): seen.add(f); q.append(f)
    return {p[len(R):] for p in seen}
static = closure(B + "🧭️invocation/🕸️graph/🟦️.ts", False); whole = closure(B + "🧭️invocation/🕸️graph/🟦️.ts", True); infer = {p for p in static if "/🕸️graph/" in p or "/🪪️graph-state/" in p}
tools = json.load(open(R + ".cache/f/sidecars/cache.runtime-closure.json")); LIB = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
print("files: static closure", len(static), "| with dynamic imports", len(whole), "| of the static ones in graph folders", len(infer))
rows = []
for d in sorted(glob.glob(H + "*rollback-2026-12-*")):
    files = [os.path.relpath(os.path.join(a, f), d) for a, _, fs in os.walk(d) for f in fs if not f.startswith("._") and f != "rollback.json"]
    files = [f[f.index("🧰️framework"):] for f in files if "🧰️framework" in f]
    if not files: continue
    code = [f for f in files if "🧪️tests" not in f and "/🧫️" not in f and f.endswith((".ts", ".mjs", ".json"))]
    rows.append((os.path.basename(d), re.search(r"rollback-2026-12-(\d+)", d).group(1), len(files), sum(f.startswith((LIB, "🧰️framework/🔨️modules/🏃️process")) for f in code), sum(f in static for f in code), sum(f in whole for f in code), sum(f in infer for f in code)))
for label, pick in (("all", lambda r: True), ("28 Dec", lambda r: r[1] == "28"), ("29 Dec", lambda r: r[1] == "29")):
    s = [r for r in rows if pick(r)]
    print(f"{label}: landings {len(s)} | touch tool code {sum(r[3] > 0 for r in s)} | static closure of the plan {sum(r[4] > 0 for r in s)} | with dynamic imports {sum(r[5] > 0 for r in s)} | graph folders only {sum(r[6] > 0 for r in s)}")
print("days:", dict(collections.Counter(r[1] for r in rows)))

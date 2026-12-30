"""🧮️ Read-only: counts, measured sizes and group-B stability of the units in a scope census. Run: python3 -I release-plan-scope-report.py <scope.json>"""
import json, sys, collections, statistics, re
ROOT = "/Users/ueli/Documents/semio"
TELEMETRY = ["/Users/ueli/.l/3f08/x/p-16c1dec9/m/components/build-telemetry/units.jsonl", ROOT + "/.cache/b/r/m/build-telemetry/units-darwin-arm64.jsonl"]
data = json.load(open(sys.argv[1]))
seen = {}
for path in TELEMETRY:
    for line in open(path):
        try: row = json.loads(line)
        except ValueError: continue
        parts = row["key"].split("|")
        if len(parts) == 4: seen[tuple(parts)] = row
sizes = collections.defaultdict(dict)
for (crate, target, profile, kind), row in seen.items():
    name = crate.split("@")[-1].split("#")[0]
    family = "wasm32" if target.startswith("wasm32") else "host"
    rank = ("release" in profile, target.startswith("wasm32"), row["atMs"])
    slot = (family, kind == "bin" and name.startswith("build_script"))
    if name not in sizes[slot] or rank > sizes[slot][name][0]: sizes[slot][name] = (rank, row, target, profile)

def units(graph):
    keys, edges = [], []
    for unit in graph:
        keys.append(None if unit["mode"] == "run-custom-build" else (unit["pkg_id"], unit["target"]["name"], unit["platform"] or "host", tuple(unit["features"]), unit["mode"], tuple(unit["target"]["kind"])))
    for unit in graph: edges.append([d["index"] for d in unit["dependencies"]])
    return keys, edges

def changed(pkg_id):
    return "📕️norm" in pkg_id or "semio-plugin-reactor-core" in pkg_id or "semio-plugin-testing-caller" in pkg_id or bool(re.search(r"%F0%9F%93%95%EF%B8%8Fnorm", pkg_id, re.I))

def stable(graph):
    keys, edges = units(graph)
    memo = {}
    for start in range(len(graph)):
        stack = [start]
        while stack:
            at = stack[-1]
            if at in memo: stack.pop(); continue
            missing = [d for d in edges[at] if d not in memo]
            if missing: stack.extend(missing); continue
            memo[at] = not changed(graph[at]["pkg_id"]) and all(memo[d] for d in edges[at]); stack.pop()
    return {keys[i] for i in range(len(graph)) if keys[i] and memo[i]}

sets = {name: {k for k in units(g)[0] if k} for name, g in data.items() if g}
components = [n for n in sets if not n.startswith("job:") and n != "five"]
five = sets["five"]; jobs = set().union(*[s for n, s in sets.items() if n.startswith("job:")])
common = set.intersection(*[sets[n] for n in components])
print("five together", len(five), "common to all five", len(common), "jobs", len(jobs), "shared with five", len(five & jobs), "total", len(five | jobs))
for name in components: print(" ", name, "units", len(sets[name]), "beyond common", len(sets[name] - common))
for name in sorted(sets):
    if name.startswith("job:"): print(" ", name, len(sets[name]))
quiet = set().union(*[stable(g) for n, g in data.items() if g])
everything = five | jobs
print("stable under group B", len(everything & quiet), "of", len(everything), "| five:", len(five & quiet), "of", len(five), "| jobs:", len(jobs & quiet), "of", len(jobs))
libs = {k for k in everything & quiet if k[5] in (("lib",), ("rlib",))}
print("stable plain libraries", len(libs), "of them wasm32", sum(k[2] != "host" for k in libs))

def measure(keys, label):
    total = hit = 0; bytes_ = 0.0; wall = 0.0; missed = collections.Counter(); found = {"wasm32": [], "host": []}
    rows = []
    for k in keys:
        family = "host" if k[2] == "host" else "wasm32"
        name = k[1].replace("-", "_")
        script = "custom-build" in k[5]
        got = sizes[(family, script)].get(name) or (sizes[("host", script)].get(name) if family == "host" else None)
        rows.append((family, got))
        if got: found[family].append(got[1])
    mean = {f: statistics.mean(r["outputBytes"] for r in v) if v else 0 for f, v in found.items()}
    meanwall = {f: statistics.mean(r["wallMs"] for r in v) if v else 0 for f, v in found.items()}
    for family, got in rows:
        bytes_ += got[1]["outputBytes"] if got else mean[family]
        wall += got[1]["wallMs"] if got else meanwall[family]
    for family in ("wasm32", "host"):
        n = sum(1 for f, _ in rows if f == family)
        print("  ", label, family, "units", n, "with a record", len(found[family]), "mean MB %.2f" % (mean[family] / 1e6), "max peak MiB %.0f" % (max((r["peakRssBytes"] for r in found[family]), default=0) / 2**20))
    print("  ", label, "output GiB %.1f" % (bytes_ / 2**30), "compile seconds (one core chain) %.0f" % (wall / 1000))

measure(five, "five"); measure(jobs - five, "jobs"); measure(everything & quiet, "stable")
profiles = collections.Counter((t, p) for slot in sizes.values() for _, _, t, p in slot.values() if t.startswith("wasm32"))
print(profiles.most_common(4))
big = sorted((r for (c, t, p, kind), r in seen.items() if t.startswith("wasm32")), key=lambda r: -r["outputBytes"])[:5]
for r in big: print("  big", r["key"][-90:], "MB %.0f" % (r["outputBytes"] / 1e6), "peak MiB %.0f" % (r["peakRssBytes"] / 2**20))

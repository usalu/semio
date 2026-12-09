"""📏️ Measures the Rust source-boundary bytes of every unit of the install closure at once and lists every overflow against 262144 bytes, 32 files and the unitLimits of the caching policy.
@see ../source-boundary-audit.py the measurement rules of the admission check
@see 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json sourceBoundary
"""
import importlib.util, json, os, re, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("sba", HERE.parent / "source-boundary-audit.py")
sba = importlib.util.module_from_spec(spec); spec.loader.exec_module(sba)
ROOT = Path(os.environ.get("ROOT", Path.cwd()))
START = os.environ.get("START", "semio-framework-repo-cli")
POLICY = json.load(open(ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json"))["storage"]["sourceBoundary"]
LIMITS = {(r["packageName"], r["kind"]): r for r in POLICY["unitLimits"]}
lock = open(ROOT / "Cargo.lock").read()
graph = {}
for block in lock.split("[[package]]")[1:]:
    name = re.search(r'name = "([^"]+)"', block).group(1)
    deps = re.search(r"dependencies = \[(.*?)\]", block, re.S)
    graph.setdefault(name, set()).update(re.findall(r'"([^" ]+)(?: [^"]*)?"', deps.group(1)) if deps else [])
seen, todo = set(), [START]
while todo:
    n = todo.pop()
    if n in seen or n not in graph: continue
    seen.add(n); todo.extend(graph[n])
manifests = {}
for line in open(ROOT / "Cargo.toml"):
    m = re.match(r'\s*"([^"]+)",', line)
    if m:
        p = ROOT / m.group(1) / "Cargo.toml"
        if p.is_file():
            i = sba.manifest_info(p)
            if i: manifests[i["name"]] = (p, i)
cache = {}
rows = []
for name in sorted(seen):
    if name not in manifests: continue
    path, info = manifests[name]
    for group, label, entry, test, feats in sba.units_of(info):
        if group != "build": continue
        files, size, issues = sba.closure(str(entry), sba.unit_cfg("macos", feats, test), cache)
        kind = "library" if label.startswith("lib") else "binary"
        lim = LIMITS.get((name, kind), {})
        mb, mf = lim.get("maxSourceBytes", POLICY["maxSourceBytes"]), lim.get("maxSourceFiles", POLICY["maxSourceFiles"])
        rows.append((size / mb, name, label, files, mf, size, mb))
rows.sort(reverse=True)
print(f"units={len(rows)} packages_in_closure={len(seen)}")
for r in rows:
    if r[0] > float(os.environ.get("SHOW", "1")) or r[3] > r[4]:
        print(f"{100*r[0]:6.1f}% {r[1]} {r[2]} {r[3]}/{r[4]} files {r[5]}/{r[6]} B")

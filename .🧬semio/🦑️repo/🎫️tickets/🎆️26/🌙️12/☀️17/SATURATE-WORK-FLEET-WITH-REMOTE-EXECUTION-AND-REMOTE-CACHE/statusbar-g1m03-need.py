"""The dependency closure of the console crates in the g1-m03 copy: which are new, differ or equal on live, and what they import."""
import collections, json, os, subprocess, sys
out, bun = sys.argv[1], sys.argv[2]
D = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/"
def T(p): return os.path.join(out, "tree", p)
def toml(paths):
    return json.loads(subprocess.run([bun, "-e", "const l=JSON.parse(await Bun.stdin.text());console.log(JSON.stringify(l.map(t=>Bun.TOML.parse(t))))"], input=json.dumps([open(p).read() for p in paths]).encode(), capture_output=True, check=True, cwd="/").stdout)
shared = toml([T("Cargo.toml")])[0]["workspace"].get("dependencies", {})
crates = json.load(open(out + "/layers.json"))["crates"]
def deps(c):
    t = toml([T(c) if os.path.isfile(T(c)) else c])[0]
    found = [t.get(k, {}) for k in ("dependencies", "build-dependencies")] + [x.get("dependencies", {}) for x in t.get("target", {}).values()]
    for table in found:
        for name, spec in table.items():
            if not isinstance(spec, dict): continue
            if spec.get("workspace") is True:
                ws = shared.get(name)
                if isinstance(ws, dict) and "path" in ws: yield name, os.path.normpath(ws["path"]) + "/Cargo.toml"
            elif "path" in spec: yield name, os.path.normpath(os.path.join(os.path.dirname(c), spec["path"])) + "/Cargo.toml"
roots = [D + "🎛️console/%s/📦️packages/🦀️rust/Cargo.toml" % x for x in ("🧠️kernel", "⌨️terminal", "🌐️web")]
def short(c): return c.replace("🧰️framework/", "").replace("🛍️products/🦑️repo/🔨️modules/", "repo:").replace("/📦️packages/🦀️rust/Cargo.toml", "").replace("🔨️modules/", "")
seen, queue, edges = set(), list(roots), {}
while queue:
    c = queue.pop()
    if c in seen: continue
    seen.add(c); edges[c] = [p for _, p in deps(c)]; queue += edges[c]
rows = collections.defaultdict(list)
for c in seen:
    state = "new" if not os.path.isfile(c) else ("differs" if c in crates else "same")
    rows[state].append(c)
for state in ("new", "differs", "same"):
    print(state, len(rows[state]))
    if state != "same":
        for c in sorted(rows[state]): print("   ", short(c), len(crates.get(c, {}).get("files", {})))
json.dump({"edges": edges, "rows": rows}, open(out + "/console-need.json", "w"), ensure_ascii=False, indent=1)

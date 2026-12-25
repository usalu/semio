"""🪜️ Writes compile-groups-ccy-1224.md: the BIM packages and their dependencies in ccy whose sources or manifests differ from ccx, and the packages among them depending on those, in dependency levels (lowest first). usage: python3 -I compile-groups-ccy-1224.py"""
import filecmp, os, re, tomllib
home = os.path.expanduser("~/.frz"); new, old = home + "/ccy", home + "/ccx"
skip = {"node_modules", "target", "dist", ".git", "🗑️generated"}
crates = {}
for top in ("🧰️framework", "✏️s", "🌎️hub"):
    for folder, folders, files in os.walk(f"{new}/{top}"):
        folders[:] = [x for x in folders if x not in skip]
        if "Cargo.toml" in files:
            data = tomllib.load(open(folder + "/Cargo.toml", "rb"))
            if "package" in data:
                crates[data["package"]["name"]] = (os.path.relpath(folder, new), data)
def differs(path):
    other = old + path[len(new):]
    return not os.path.exists(other) or not filecmp.cmp(path, other, shallow=False)
def closure(root):
    seen, todo = set(), [root]
    while todo:
        path = todo.pop()
        if path in seen or not os.path.isfile(path):
            continue
        seen.add(path)
        if path.endswith(".rs"):
            text = open(path, encoding="utf-8").read()
            todo += [os.path.normpath(os.path.join(os.path.dirname(path), m)) for m in re.findall(r'(?:#\[path\s*=\s*|include_str!\(|include_bytes!\(|include!\()"([^"]+)"', text)]
    return seen
def shared(data, folder):
    at = os.path.normpath(os.path.join(new, folder, data["package"].get("workspace", ".")))
    while at.startswith(new):
        file = at + "/Cargo.toml"
        if os.path.isfile(file):
            found = tomllib.load(open(file, "rb")).get("workspace")
            if found is not None:
                return found.get("dependencies", {})
        at = os.path.dirname(at)
    return {}
changed, edges = set(), {}
for name, (folder, data) in crates.items():
    common = shared(data, folder)
    named = set()
    for key, value in data.get("dependencies", {}).items():
        value = value if isinstance(value, dict) else {}
        base = common.get(key, {}) if value.get("workspace") else {}
        named.add(value.get("package") or (base.get("package") if isinstance(base, dict) else None) or key)
    edges[name] = named & set(crates)
keep, todo = set(), [n for n, (folder, _) in crates.items() if folder.startswith("✏️s/🔌️plugins/🏙️bim/")]
while todo:
    name = todo.pop()
    if name not in keep:
        keep.add(name)
        todo += edges[name]
edges = {name: edges[name] for name in keep}
for name in keep:
    folder, data = crates[name]
    lib = os.path.normpath(os.path.join(new, folder, data.get("lib", {}).get("path", "src/lib.rs")))
    if differs(f"{new}/{folder}/Cargo.toml") or any(differs(p) for p in closure(lib)):
        changed.add(name)
users = {}
for name, deps in edges.items():
    for dep in deps:
        users.setdefault(dep, set()).add(name)
affected, todo = set(changed), list(changed)
while todo:
    for user in users.get(todo.pop(), ()):
        if user not in affected:
            affected.add(user)
            todo.append(user)
level, visiting = {}, set()
def depth(name):
    if name in level:
        return level[name]
    if name in visiting:
        raise SystemExit("dependency cycle at " + name)
    visiting.add(name)
    level[name] = 1 + max((depth(d) for d in edges[name] if d in affected), default=-1)
    visiting.discard(name)
    return level[name]
for name in affected:
    depth(name)
ordered = sorted(affected, key=lambda n: (level[n], n))
size = 60
groups = [ordered[i:i + size] for i in range(0, len(ordered), size)]
patch = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "early-cutoff-1224-ccy-reviewed.patch"), encoding="utf-8").read()
touched = {os.path.normpath(os.path.join(new, line[6:].split("\t")[0])) for line in patch.split("\n") if line.startswith("+++ b/") and "🧪️tests" in line}
laws = sorted(n for n in affected if closure(os.path.normpath(os.path.join(new, crates[n][0], crates[n][1].get("lib", {}).get("path", "src/lib.rs")))) & touched)
out = ["# 🪜️ Compile groups for `~/.frz/ccy` (written, not run)", "",
       f"{len(changed)} packages differ from `ccx` (BIM packages and their dependencies); with the packages among them that depend on those {len(affected)}, {1 + max(level.values())} dependency levels deep, cut here into {len(groups)} batches of at most {size} in dependency order. Run `cargo check` batch by batch, lowest first, as in round 5, so the first errors come early. Changed packages are listed before their batch. Test targets follow once all batches are clean.", "",
       "## First the laws of the early cutoff", "", "Removable alone by reversing `early-cutoff-1224-ccy-reviewed.patch` (notes `early-cutoff-1224.md`). Run as tests once their batches are clean.", "", "```", " ".join(f"-p {n}" for n in laws), "```", ""]
for index, rows in enumerate(groups, 1):
    mine = [n for n in rows if n in changed]
    out += [f"## Batch {index} (levels {level[rows[0]]}–{level[rows[-1]]}, {len(rows)} packages, {len(mine)} changed)", "", "Changed: " + (", ".join(f"`{n}`" for n in mine) or "none"), "", "```", " ".join(f"-p {n}" for n in rows), "```", ""]
open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "compile-groups-ccy-1224.md"), "w").write("\n".join(out))
print("changed", len(changed), "affected", len(affected), "batches", len(groups), "cutoff law packages", len(laws))

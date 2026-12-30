import json
import sys
import tomllib
from collections import defaultdict
from pathlib import Path


def cargo_edges(lock, aliases):
    candidates = defaultdict(list)
    for row in lock.get("package", []):
        candidates[row["name"]].append(row)
    for name, rows in candidates.items():
        local = [row for row in rows if "source" not in row]
        if len(local) != 1 or len(aliases[name]) != 1:
            continue
        for key in local[0].get("dependencies", []):
            parts = key.split()
            if len(parts) > 2:
                continue
            resolved = [row for row in candidates[parts[0]] if len(parts) == 1 or row["version"] == parts[1]]
            if len(resolved) == 1 and "source" not in resolved[0] and len(aliases[parts[0]]) == 1:
                yield next(iter(aliases[name])), next(iter(aliases[parts[0]]))


if sys.argv[1] == "--cargo-files":
    aliases = defaultdict(set)
    lock = tomllib.loads(Path("Cargo.lock").read_text())
    for line in sys.stdin:
        path = Path(line.rstrip("\n"))
        try:
            manifest = tomllib.loads(path.read_text())
        except (OSError, ValueError):
            continue
        if name := manifest.get("package", {}).get("name"):
            aliases[name].add(str(path))
    packages = [row for row in lock["package"] if "source" not in row and len(aliases[row["name"]]) == 1]
    print(json.dumps({"workspaceCrates": len(packages), "resolvableCargoEdges": len(set(cargo_edges(lock, aliases)))}))
    raise SystemExit(0)

if sys.argv[1] == "--workspace":
    root = Path(sys.argv[2])
    projects = json.load(sys.stdin)["projects"]
    aliases = defaultdict(set)
    for project in projects:
        try:
            manifest = tomllib.loads((root / project["root"] / "Cargo.toml").read_text())
        except (OSError, ValueError):
            continue
        if name := manifest.get("package", {}).get("name"):
            aliases[name].add(project["id"])
    lock = tomllib.loads((root / "Cargo.lock").read_text())
    print(json.dumps({"observedProjects": len(projects), "cargoEdges": len(set(cargo_edges(lock, aliases)))}))
    raise SystemExit(0)

cases = json.loads(Path(sys.argv[1]).read_text())
root = {row["id"]: row["root"] for row in cases["projects"]}
edges = defaultdict(lambda: defaultdict(set))
cargo = defaultdict(set)
npm = defaultdict(set)
for id, manifest in cases["manifests"].items():
    if alias := manifest.get("cargo"):
        cargo[alias].add(id)
    if alias := manifest.get("package", {}).get("name"):
        npm[alias].add(id)
for parent, child in cargo_edges(tomllib.loads(cases["lock"]), cargo):
    edges[parent][child].add("cargo-lock")
for id, manifest in cases["manifests"].items():
    for alias, version in manifest.get("package", {}).get("dependencies", {}).items():
        if version.startswith("workspace:") and len(npm[alias]) == 1:
            edges[id][next(iter(npm[alias]))].add("package-manifest")
    for child in manifest.get("project", {}).get("implicitDependencies", []):
        if child in root:
            edges[id][child].add("project-manifest")
published = cases["published"]
for edge in published["dependencies"]:
    parent, child = edge["source"], edge["target"]
    if all(published["projects"][id]["root"] == root[id] for id in (parent, child)):
        edges[parent][child].add("workspace-graph")
actual = [
    {"id": id, "crateName": next((key for key,ids in cargo.items() if ids=={id}),None), "dependencies": sorted(edges[id]), "source": ",".join(sorted(set().union(*edges[id].values()))) or "none"}
    for id in sorted(root)
]
assert actual == cases["expected"]
print("Independent Python TOML and JSON readers matched the dependency fixture.")

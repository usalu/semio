import functools
import tomllib
from pathlib import Path

root = Path("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster").resolve()
@functools.cache
def read(path):
    return tomllib.loads(path.read_text(encoding="utf-8"))

def workspace_of(manifest):
    document = read(manifest)
    if "workspace" in document:
        return manifest
    declared = document.get("package", {}).get("workspace")
    if declared:
        return (manifest.parent / declared / "Cargo.toml").resolve()
    for parent in manifest.parent.parents:
        outer = parent / "Cargo.toml"
        if outer.is_file() and "workspace" in read(outer):
            return outer

lock = read(root / "Cargo.lock")["package"]
locked = {p["name"]: p for p in lock if "source" not in p}
hub_locked = {p["name"]: p for p in read(Path("🌎️hub/Cargo.lock"))["package"] if "source" not in p}
manifest = root / "Cargo.toml"
members = {
    (p / "Cargo.toml").resolve()
    for pattern in read(manifest)["workspace"]["members"]
    for p in root.glob(pattern)
    if (p / "Cargo.toml").is_file()
}
seen = set()
pending = list(members)
while pending:
    path = pending.pop()
    if path in seen:
        continue
    seen.add(path)
    package = read(path)
    name = package.get("package", {}).get("name")
    if not name:
        continue
    expected = locked.get(name)
    if not expected:
        print("package missing", name, "in_hub", name in hub_locked)
    declared = set(dep.split(" ")[0] for dep in expected.get("dependencies", [])) if expected else set()
    groups = [package, *package.get("target", {}).values()]
    workspace = workspace_of(path)
    if not workspace:
        continue
    inherited = read(workspace)["workspace"].get("dependencies", {})
    tables = ("dependencies", "build-dependencies", "dev-dependencies") if path in members else ("dependencies", "build-dependencies")
    for group in groups:
        for name_of_table in tables:
            for alias, edge in group.get(name_of_table, {}).items():
                edge = {"version": edge} if isinstance(edge, str) else edge
                optional = edge.get("optional", False)
                at = path.parent
                if edge.get("workspace"):
                    effective = inherited.get(alias, {})
                    edge = {"version": effective} if isinstance(effective, str) else effective
                    at = workspace.parent
                dep_name = edge.get("package", alias)
                if "path" in edge:
                    child = (at / edge["path"] / "Cargo.toml").resolve()
                    if not child.is_file():
                        print("manifest missing", name, dep_name, child)
                        continue
                    dep_name = read(child).get("package", {}).get("name", dep_name)
                    if not optional or dep_name in declared:
                        pending.append(child)
                if expected and (not optional or path in members) and dep_name not in declared:
                    hub_edges = hub_locked.get(name, {}).get("dependencies", [])
                    print("edge missing", name, "->", dep_name, "in_hub", any(d.split()[0] == dep_name for d in hub_edges))
print("visited", len(seen), "local manifests,", len(members), "workspace members")

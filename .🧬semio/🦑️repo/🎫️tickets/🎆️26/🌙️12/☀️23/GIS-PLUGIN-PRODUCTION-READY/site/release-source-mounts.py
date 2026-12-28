"""🧭 Collects ordinary local library mounts reachable from the GIS and Stdio components."""

from collections import deque
import json
from pathlib import Path
import sys
import tomllib

ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
OUTPUT = Path(__file__).resolve().parent.parent / "🗑️generated" / "site"
COMPONENTS = {"semio-hub-gis-component", "semio-hub-stdio-component"}


def manifest(path):
    return tomllib.loads(path.read_text(encoding="utf-8"))


def workspace(package_file, data):
    declared = data["package"].get("workspace")
    if declared:
        location = (package_file.parent / declared).resolve()
        return location, manifest(location / "Cargo.toml").get("workspace", {})
    for location in package_file.parents:
        candidate = location / "Cargo.toml"
        if candidate.is_file():
            scope = manifest(candidate).get("workspace")
            if scope is not None:
                return location, scope
    return package_file.parent, {}


def dependencies(data):
    yield from data.get("dependencies", {}).items()
    for name, config in data.get("target", {}).items():
        if "wasm" in name or "wasi" in name or "not(" in name:
            yield from config.get("dependencies", {}).items()


if sys.argv[2:] == ["renderers"]:
    roots = [
        ROOT / "🧰️framework/🔨️modules/🗺️surface",
        ROOT / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph",
    ]
    entries = {}
    for location in roots:
        package_file = location / "🧩️component/📦️packages/🦀️rust/Cargo.toml"
        entries[manifest(package_file)["package"]["name"]] = package_file
    target_os, target_env = "unknown", ""
else:
    hub = ROOT / "🌎️hub"
    members = manifest(hub / "Cargo.toml")["workspace"]["members"]
    entries = {}
    for member in members:
        for folder in hub.glob(member):
            package_file = folder / "Cargo.toml"
            name = manifest(package_file).get("package", {}).get("name")
            if name in COMPONENTS:
                entries[name] = package_file
    if entries.keys() != COMPONENTS:
        raise SystemExit(f"Missing component roots: {COMPONENTS - entries.keys()}")
    target_os, target_env = "wasi", "p2"

remaining = deque(entries.values())
visited = set()
out = []
while remaining:
    package_file = remaining.popleft().resolve()
    if package_file in visited:
        continue
    visited.add(package_file)
    data = manifest(package_file)
    base, scope = workspace(package_file, data)
    features = data.get("features", {})
    cfg_features = [name for name in features if name == "default" or name in features.get("default", [])]
    out.append({
        "name": data["package"]["name"],
        "directory": str(package_file.parent),
        "entry": str(package_file.parent / data.get("lib", {}).get("path", "src/lib.rs")),
        "features": cfg_features,
    })
    for name, edge in dependencies(data):
        if not isinstance(edge, dict):
            continue
        if edge.get("workspace"):
            inherited = scope.get("dependencies", {}).get(name)
            folder = base
        else:
            inherited = edge
            folder = package_file.parent
        if isinstance(inherited, dict) and "path" in inherited:
            remaining.append(folder / inherited["path"] / "Cargo.toml")

OUTPUT.mkdir(exist_ok=True)
target = OUTPUT / "release-source-mounts.json"
target.write_text(json.dumps({"root": str(ROOT), "targetOs": target_os, "targetEnv": target_env, "packages": sorted(out, key=lambda row: row["name"])}), encoding="utf-8")
print(f"{len(out)} candidate production library mounts from {', '.join(entries)}")

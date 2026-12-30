"""🔎️ Checks required direct manifest dependencies against the live Hub lock."""
from pathlib import Path
import collections
import os
import tomllib

workspace = Path.cwd()
lock = tomllib.loads(Path("🌎️hub/Cargo.lock").read_text(encoding="utf-8"))
local = {row["name"]: row for row in lock["package"] if "source" not in row}
files = collections.defaultdict(list)
cache = {}
for root in ("✏️s", "🌎️hub", "🧰️framework"):
    for current, dirs, names in os.walk(root):
        dirs[:] = [name for name in dirs if not name.startswith(".") and name not in ("target", "node_modules", "🤖️generated")]
        if "Cargo.toml" not in names:
            continue
        path = (Path(current) / "Cargo.toml").resolve()
        src = path.read_text(encoding="utf-8")
        try:
            manifest = tomllib.loads(src)
        except tomllib.TOMLDecodeError:
            continue
        cache[path] = manifest
        name = manifest.get("package", {}).get("name")
        if name in local:
            files[name].append(path)

def workspace_specs(path, manifest):
    relative = manifest.get("package", {}).get("workspace")
    if relative is not None:
        candidates = [(path.parent / relative / "Cargo.toml").resolve()]
    else:
        candidates = [parent / "Cargo.toml" for parent in path.parents if parent.is_relative_to(workspace)]
    for candidate in candidates:
        held = cache.get(candidate)
        if held and "workspace" in held:
            return held["workspace"].get("dependencies", {})
    return {}

findings = []
audited = 0
for name, row in local.items():
    if len(files[name]) != 1:
        continue
    (path,) = files[name]
    manifest = cache[path]
    specs = workspace_specs(path, manifest)
    targets = {v.split(" ", 1)[0] for v in row.get("dependencies", [])}
    audited += 1
    for alias, edge in manifest.get("dependencies", {}).items():
        if isinstance(edge, str) or edge.get("optional"):
            continue
        inherited = specs.get(alias, {}) if edge.get("workspace") else {}
        if isinstance(inherited, str):
            inherited = {}
        dependency = edge.get("package", inherited.get("package", alias))
        if dependency in local and dependency not in targets:
            findings.append((name, dependency, str(path.relative_to(workspace))))
for row in sorted(findings):
    print(*row)
print(f"Audited {audited} unique manifests for {len(local)} local packages; {len(findings)} guaranteed local dependency edges absent")

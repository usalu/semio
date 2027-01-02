"""🗺️ Enumerate initial local Rust source units for the Draw build floor."""
import json
from pathlib import Path
import sys
import tomllib

root = Path.cwd()
pending = [Path(arg).resolve() for arg in sys.argv[1:]]
seen = set()
units = []
while pending:
    manifest = pending.pop()
    if manifest in seen:
        continue
    seen.add(manifest)
    if not manifest.is_file():
        print(f"missing manifest {manifest.relative_to(root)}", file=sys.stderr)
        continue
    data = tomllib.loads(manifest.read_text())
    package = data.get("package", {})
    rows = [data.get("lib", {})]
    if manifest == Path(sys.argv[1]).resolve():
        rows.extend(data.get("bin", []))
    if package.get("build") not in (False, None):
        rows.append({"path": package["build"]})
    paths = [str((manifest.parent / row["path"]).resolve().relative_to(root)) for row in rows if isinstance(row.get("path"), str)]
    if paths:
        units.append(dict(name=package["name"], owner=str(manifest.parent.relative_to(root)), paths=paths))
    workspace = manifest.parent / package.get("workspace", ".") / "Cargo.toml"
    workspace_data = tomllib.loads(workspace.read_text()).get("workspace", {}).get("dependencies", {}) if workspace.is_file() else {}
    for table in (data, *data.get("target", {}).values()):
        for kind in ("dependencies", "build-dependencies"):
            for name, dependency in table.get(kind, {}).items():
                if not isinstance(dependency, dict):
                    continue
                base = manifest.parent
                if dependency.get("workspace"):
                    base = workspace.parent
                    dependency = workspace_data.get(name)
                if isinstance(dependency, dict) and "path" in dependency:
                    pending.append((base / dependency["path"] / "Cargo.toml").resolve())
print(json.dumps(sorted(units, key=lambda unit: unit["name"]), ensure_ascii=False))

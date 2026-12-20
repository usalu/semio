"""🔎 Compare hub workspace members to local Cargo lock package entries."""
import glob
import tomllib
from pathlib import Path

root = Path("🌎️hub")
workspace = tomllib.loads((root / "Cargo.toml").read_text())
lock = tomllib.loads((root / "Cargo.lock").read_text())
locked = {entry["name"]: entry for entry in lock["package"] if "source" not in entry}
members = set()
missing_dependencies = []
for pattern in workspace["workspace"]["members"]:
    for path in glob.glob(str(root / pattern / "Cargo.toml")):
        value = tomllib.loads(Path(path).read_text())
        if "name" in value.get("package", {}):
            name = value["package"]["name"]
            members.add(name)
            declared = set()
            tables = [value, *value.get("target", {}).values()]
            for table in tables:
                for section in ("dependencies", "dev-dependencies", "build-dependencies"):
                    for alias, spec in table.get(section, {}).items():
                        if isinstance(spec, dict):
                            resolved = workspace["workspace"].get("dependencies", {}).get(alias, {}) if spec.get("workspace") else spec
                            if isinstance(resolved, dict) and "path" in resolved:
                                declared.add(resolved.get("package", alias))
            current = {item.split(" ")[0] for item in locked.get(name, {}).get("dependencies", [])}
            missing_dependencies.extend((name, dependency) for dependency in declared - current)
for name in sorted(members - locked.keys()):
    print(name)
for name, dependency in sorted(missing_dependencies):
    print(f"{name} -> {dependency}")
print(f"workspace={len(members)} missing={len(members - locked.keys())} missing_path_edges={len(missing_dependencies)}")

from pathlib import Path
import sys
import tomllib

workspace = Path(sys.argv[1]) if len(sys.argv) > 1 else Path.cwd()
root = workspace / "Cargo.toml"
workspace_config = tomllib.loads(root.read_text())["workspace"]
manifest_paths = {root}
missing = set()
for member in workspace_config["members"]:
    paths = list(workspace.glob(member))
    if not paths:
        missing.add(f"workspace member {member}")
    manifest_paths.update(p / "Cargo.toml" for p in paths)
for dependency, definition in workspace_config.get("dependencies", {}).items():
    if isinstance(definition, dict) and "path" in definition:
        path = workspace / definition["path"] / "Cargo.toml"
        if path.is_file():
            manifest_paths.add(path)
        else:
            missing.add(f"workspace dependency {dependency}: {path.relative_to(workspace)}")
seen = set()
while manifest_paths:
    manifest_path = manifest_paths.pop()
    if not manifest_path.is_file():
        missing.add(f"workspace manifest {manifest_path.relative_to(workspace)}")
        continue
    canonical = manifest_path.resolve()
    if canonical in seen:
        continue
    seen.add(canonical)
    config = tomllib.loads(manifest_path.read_text())
    for tables in [config, *config.get("target", {}).values()]:
        for label in ("dependencies", "dev-dependencies", "build-dependencies"):
            for name, options in tables.get(label, {}).items():
                if not isinstance(options, dict) or "path" not in options:
                    continue
                target = manifest_path.parent / options["path"] / "Cargo.toml"
                if not target.is_file():
                    missing.add(f"{manifest_path.relative_to(workspace)} -> {name}: {options['path']}")
                    continue
                package = tomllib.loads(target.read_text()).get("package", {})
                if package.get("name") != options.get("package", name):
                    missing.add(f"{manifest_path.relative_to(workspace)} -> {name}: unexpected package {package.get('name')}")
                manifest_paths.add(target)
for issue in sorted(missing):
    print(issue)
print(f"Inspected {len(seen)} physical manifests, found {len(missing)} issues")
sys.exit(bool(missing))

import pathlib
import sys
import tomllib

capture = pathlib.Path("/Users/ueli/.lv/o/3f08/c/8e6f76774500")
live = pathlib.Path.cwd()
roots = [
    "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d",
    "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d",
    "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster",
]
for root in roots:
    pending = [capture / root / "Cargo.toml"]
    seen = set()
    missing = {}
    malformed = []
    while pending:
        path = pending.pop().resolve()
        if path in seen:
            continue
        seen.add(path)
        if not path.is_file():
            try:
                relative = path.relative_to(capture)
                missing[str(relative)] = (live / relative).is_file()
            except ValueError:
                missing[str(path)] = False
            continue
        try:
            data = tomllib.loads(path.read_text())
        except Exception as error:
            malformed.append((str(path), str(error)))
            continue
        if "workspace" in data:
            for pattern in data["workspace"].get("members", []):
                pending.extend(p / "Cargo.toml" for p in ([path.parent] if pattern == "." else path.parent.glob(pattern)) if p.is_dir())
        if "package" not in data:
            continue
        explicit = data["package"].get("workspace")
        if explicit:
            workspace = (path.parent / explicit / "Cargo.toml").resolve()
        else:
            workspace = next((p / "Cargo.toml" for p in path.parent.parents if (p / "Cargo.toml").is_file() and "workspace" in tomllib.loads((p / "Cargo.toml").read_text())), None)
        if not workspace or not workspace.is_file():
            missing[str(workspace)] = False
            continue
        declared = tomllib.loads(workspace.read_text()).get("workspace", {}).get("dependencies", {})
        for section in [data, *data.get("target", {}).values()]:
            for group in ("dependencies", "dev-dependencies", "build-dependencies"):
                for name, value in section.get(group, {}).items():
                    if not isinstance(value, dict):
                        continue
                    base = path.parent
                    if value.get("workspace"):
                        if name not in declared:
                            malformed.append((str(path), f"workspace dependency {name} absent in {workspace}"))
                            continue
                        value = declared[name]
                        base = workspace.parent
                    if isinstance(value, dict) and "path" in value:
                        pending.append(base / value["path"] / "Cargo.toml")
    print(root, "visited", len(seen), "missing", len(missing), "malformed", len(malformed))
    for path, exists_live in sorted(missing.items()):
        print("  missing", path, "live", exists_live)
    for path, error in malformed:
        print("  invalid", path, error)

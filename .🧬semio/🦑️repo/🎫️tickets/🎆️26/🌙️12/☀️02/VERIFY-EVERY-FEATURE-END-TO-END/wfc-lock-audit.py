from pathlib import Path
import tomllib

root = Path("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts")
for name in ("🧱️grid3d", "🖼️bitmap", "🔲️grid2d"):
    workspace = root / name
    declaration = tomllib.loads((workspace / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
    locked = tomllib.loads((workspace / "Cargo.lock").read_text(encoding="utf-8"))["package"]
    by_name = {row["name"]: row for row in locked if "source" not in row}
    shared = declaration.get("dependencies", {})
    missing = []
    for member in declaration["members"]:
        for directory in workspace.glob(member):
            path = directory / "Cargo.toml"
            manifest = tomllib.loads(path.read_text(encoding="utf-8"))
            package = manifest["package"]["name"]
            row = by_name.get(package)
            if row is None:
                missing.append((package, "<package>"))
                continue
            locked_names = {item.split(" ")[0] for item in row.get("dependencies", [])}
            sections = [manifest, *manifest.get("target", {}).values()]
            for section in sections:
                for category in ("dependencies", "dev-dependencies", "build-dependencies"):
                    for alias, value in section.get(category, {}).items():
                        detail = value if isinstance(value, dict) else {}
                        source = shared.get(alias, {}) if detail.get("workspace") else detail
                        actual = source.get("package", alias) if isinstance(source, dict) else alias
                        if actual not in locked_names:
                            missing.append((package, actual))
    print(name, "missing declared package/dependency entries", len(missing))
    for package, dependency in sorted(set(missing)):
        print(" ", package, "->", dependency)

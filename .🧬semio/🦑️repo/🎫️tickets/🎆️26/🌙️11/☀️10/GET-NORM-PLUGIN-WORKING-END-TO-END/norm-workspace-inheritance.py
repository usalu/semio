import pathlib
import tomllib

root = pathlib.Path("✏️s/🔌️plugins/📕️norm")
for manifest in sorted(root.rglob("Cargo.toml")):
    data = tomllib.loads(manifest.read_text())
    if "package" not in data:
        continue
    owner = next((p / "Cargo.toml" for p in manifest.parent.parents if (p / "Cargo.toml").is_file() and "workspace" in tomllib.loads((p / "Cargo.toml").read_text())), None)
    if owner is None:
        continue
    declared = tomllib.loads(owner.read_text())["workspace"].get("dependencies", {})
    sections = [data] + list(data.get("target", {}).values())
    missing = sorted({key for section in sections for group in ("dependencies", "dev-dependencies", "build-dependencies") for key, value in section.get(group, {}).items() if isinstance(value, dict) and value.get("workspace") is True and key not in declared})
    if missing:
        print(f"{manifest}: {', '.join(missing)} (workspace {owner})")

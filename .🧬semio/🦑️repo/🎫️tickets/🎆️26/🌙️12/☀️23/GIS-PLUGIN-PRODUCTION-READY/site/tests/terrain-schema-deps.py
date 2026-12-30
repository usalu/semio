"""🧬 Check the terrain snapshot derive dependencies and both workspace locks."""
from pathlib import Path
import tomllib
root = Path.cwd()
base = root / "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain"
manifest = base / "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml"
model = tomllib.loads(manifest.read_text())
required = {"semio-framework-schema-state", "semio-framework-schema-composition"}
for name in required:
    path = (manifest.parent / model["dependencies"][name]["path"]).resolve()
    assert tomllib.loads((path / "Cargo.toml").read_text())["package"]["name"] == name
for lock in (base / "Cargo.lock", root / "🌎️hub/Cargo.lock"):
    packages = tomllib.loads(lock.read_text())["package"]
    row = next(item for item in packages if item["name"] == model["package"]["name"])
    assert required <= set(row["dependencies"]), lock
print("terrain snapshot schema dependency edges present")

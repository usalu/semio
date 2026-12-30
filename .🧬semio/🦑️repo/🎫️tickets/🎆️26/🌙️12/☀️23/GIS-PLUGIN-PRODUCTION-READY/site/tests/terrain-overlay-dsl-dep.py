"""🧬 Check the overlay derive runtime dependency and locked edges."""
from pathlib import Path
import tomllib
root = Path.cwd()
base = root / "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain"
manifest = base / "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🗺️overlays/📦️packages/🦀️rust/Cargo.toml"
model = tomllib.loads(manifest.read_text())
name = "semio-framework-dsl-record"
target = (manifest.parent / model["dependencies"][name]["path"]).resolve()
assert tomllib.loads((target / "Cargo.toml").read_text())["package"]["name"] == name
for lock in (base / "Cargo.lock", root / "🌎️hub/Cargo.lock"):
    rows = tomllib.loads(lock.read_text())["package"]
    row = next(item for item in rows if item["name"] == model["package"]["name"])
    assert name in row["dependencies"]
print("overlay derive runtime dependency and lock edges present")

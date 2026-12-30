from pathlib import Path
import re
import sys
import tomllib

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(".")
artifact = root / "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d"
manifest = artifact / "📦️packages/🦀️rust/Cargo.toml"
owner = "semio-s-artifact-wfc-2d-authoring-mutations"
crate = owner.replace("-", "_")
targets = {"change_tile_weight", "change_tile_media", "change_tile_label", "change_rule", "change_edge_relation"}
data = tomllib.loads(manifest.read_text())
assert data["package"]["name"] == "semio-s-artifact-wfc-2d"
source = (manifest.parent / data["lib"]["path"]).read_text()
assert set(re.findall(rf"pub use {crate}::standards::v1::subsets::any::schema::mutations::(\w+)::", source)) == targets
dependency = data["dependencies"].get(owner)
assert dependency and "path" in dependency, f"{owner} must be a normal dependency of the artifact root"
target = manifest.parent / dependency["path"]
target_manifest = tomllib.loads((target / "Cargo.toml").read_text())
assert target_manifest["package"]["name"] == owner
target_source = (target / target_manifest["lib"]["path"]).read_text()
for name in targets:
    section = target_source.split(f"pub mod {name} {{", 1)[1].split("}", 1)[0]
    assert all(f"pub mod {symbol};" in section for symbol in ("diff", "inverse"))
print("five WFC2D authoring reexports resolve through the normal direct dependency")

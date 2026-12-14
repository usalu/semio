import json
from pathlib import Path
import tomllib

fixture = json.loads(Path(__file__).with_name("iso16757-catalogue-owner-dec13.json").read_text(encoding="utf-8"))
model = Path(fixture["model"])
leaf = fixture["leaf"]
manifest = tomllib.loads((model / "📦️packages/🦀️rust/Cargo.toml").read_text(encoding="utf-8"))
removed = fixture["removedName"]
rust = (model / "🦀️.rs").read_text(encoding="utf-8")
assert (model / leaf).is_file()
assert f'#[path = "{leaf}"]\nmod catalogue_core;' in rust
assert 'pub use catalogue_core::' in rust
assert manifest["package"]["name"] == fixture["canonicalName"]
assert removed not in manifest["dependencies"], "the model still inherits the removed separate catalogue crate"
assert all(not feature.startswith(f"{removed}/") for feature in manifest["features"]["test-support"])
assert "dep:serde" in manifest["features"]["test-support"]
for path in fixture["locks"]:
    packages = tomllib.loads(Path(path).read_text(encoding="utf-8"))["package"]
    assert all(pkg["name"] != removed and removed not in pkg.get("dependencies", ()) for pkg in packages), path
print("The live catalogue owner, its test-support and both locked graphs agree.")

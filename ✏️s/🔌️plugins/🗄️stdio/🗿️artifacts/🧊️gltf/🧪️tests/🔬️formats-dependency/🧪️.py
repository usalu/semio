import json
import pathlib
import tomllib

here = pathlib.Path(__file__).parent
root = here.parent.parent
case = json.loads((here / "🔣️.json").read_text())
manifest = root / "📦️packages/🦀️rust/Cargo.toml"
doc = tomllib.loads(manifest.read_text())
assert doc["package"]["name"] == case["package"]
dep = doc["dependencies"][case["dependency"]]
assert dep["path"] == case["relative"]
provider = (manifest.parent / dep["path"]).resolve()
assert tomllib.loads((provider / "Cargo.toml").read_text())["package"]["name"] == case["dependency"]
source = (root / "📜️formats/🦀️.rs").read_text()
assert all("pub " in source and name in source for name in case["symbols"])
print("glTF formats dependency matches provider")

import hashlib
import json
import pathlib
import re
import sys
import tomllib

workspace, stage = map(pathlib.Path, sys.argv[1:3])
pinned = sys.argv[3]
manifest = (stage / "inventory.json").read_bytes()
assert hashlib.sha256(manifest).hexdigest() == pinned
rows = {path: (old, new) for path, old, new, *_ in json.loads(manifest)}

viewer = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/📦️packages/🦀️rust/Cargo.toml"
fixture = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧪️tests/🔭️schema4/🦀️.rs"
locks = (
    "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock",
    "🌎️hub/Cargo.lock",
)

def checked(path):
    old, new = rows[path]
    original = (workspace / path).read_bytes()
    staged = (stage / "tree" / path).read_bytes()
    assert hashlib.sha256(original).hexdigest() == old
    assert hashlib.sha256(staged).hexdigest() == new
    return staged.decode()

package = tomllib.loads(checked(viewer))
dependencies = package["dev-dependencies"]
storey_name = "semio-s-artifact-bim-model-storey-levels"
assert "testkit" in dependencies["semio-framework-job"]["features"]
storey = (workspace / viewer).parent / dependencies[storey_name]["path"] / "Cargo.toml"
assert tomllib.loads(storey.read_text())["package"]["name"] == storey_name

[target] = [row for row in package["test"] if row["name"] == "ifc4"]
assert target["required-features"] == ["testkit"]
viewer_root = (workspace / viewer).parent
wrapper = viewer_root / target["path"]
source = wrapper.read_text()
[module_path] = re.findall(r'#\[path\s*=\s*"([^"]+)"\]', source)
assert (wrapper.parent / module_path).resolve() == (workspace / fixture).resolve()
assert "with_issued_house_slab_proof" in checked(fixture)

for filename in locks:
    parsed = tomllib.loads(checked(filename))
    [entry] = [item for item in parsed["package"] if item["name"] == package["package"]["name"]]
    assert entry["dependencies"].count(storey_name) == 1
    assert sum(item["name"] == storey_name for item in parsed["package"]) == 1

print("Viewer ifc4 target, testkit, exact House fixture include, direct storey-levels dependency and both staged lock entries verified.")

"""🧾️ Cross-check Layout's mutation package boundary against TOML and the authored JSON Schema."""
import json
import re
import sys
import tomllib
from pathlib import Path

layout = Path("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout")
mutation = layout / "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations"
manifest = mutation / "📦️packages/🦀️rust/Cargo.toml"
workspace = tomllib.loads((layout / "Cargo.toml").read_text())
owner = "semio-s-artifact-layout-layout-mutations"
vocabulary = owner + "-vocabulary"

source = (mutation / "🦀️.rs").read_text()
cases = re.search(r"pub enum LayoutMutation \{([\s\S]*?)^\}", source, re.M).group(1)
rust_tags = re.findall(r"^    (\w+)\(", cases, re.M)
schema = json.loads((mutation / "🔣️.json").read_text())
json_tags = [entry["required"][0] for entry in schema["oneOf"]]
assert rust_tags == json_tags
kinds = re.findall(r'^    "([a-z-]+)",$', source, re.M)
assert [re.sub(r"(?<!^)(?=[A-Z])", "-", tag).lower() for tag in rust_tags] == kinds

runtime = tomllib.loads(manifest.read_text())
assert vocabulary in runtime["dependencies"], "the retained runtime still owns the mutation vocabulary"
relative = workspace["workspace"]["dependencies"][vocabulary]["path"]
assert relative in workspace["workspace"]["members"]
vocabulary_manifest = layout / relative / "Cargo.toml"
vocabulary_config = tomllib.loads(vocabulary_manifest.read_text())
assert vocabulary_config["package"]["name"] == vocabulary
assert not {owner, "semio-plugin"} & vocabulary_config["dependencies"].keys()
assert (vocabulary_manifest.parent / vocabulary_config["lib"]["path"]).resolve() == (mutation / "🦀️.rs").resolve()
assert 'pub mod retained;' not in source
assert 'pub mod binary;' in source and 'pub mod text;' in source

facade = (manifest.parent / runtime["lib"]["path"]).read_text()
assert "pub use semio_s_artifact_layout_layout_mutations_vocabulary::{binary, text, LayoutMutation, KINDS};" in facade
assert 'pub mod retained;' in facade
assert vocabulary + "/testkit" in runtime["features"]["testkit"]
for path in map(Path, sys.argv[1:]):
    lock = {package["name"]: package for package in tomllib.loads(path.read_text())["package"]}
    assert vocabulary in lock[owner]["dependencies"], path
    assert owner not in lock[vocabulary]["dependencies"], path
print(json.dumps({"schemaTags": len(rust_tags), "workspace": str(layout), "locks": len(sys.argv) - 1}))

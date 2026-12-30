from pathlib import Path
import re

root = Path("✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting")
model = root / "🏅️standards/🔖️1/🪆️subsets/✳️any/📦️packages/🦀️rust/🦀️.rs"
registry = root / "🤖️generated/📇️registry/🦀️.rs"
model_text = model.read_text()
registry_text = registry.read_text()
assert "pub mod graph_manifest {" in model_text
names = re.findall(r"any::schema::graph_manifest::(\w+);", registry_text)
assert names == ["rewrite_lhs"]
for name in names:
    match = re.search(r"#\[path = \"([^\"]+)\"\]\s*pub mod " + re.escape(name) + r";", model_text)
    assert match, name
    module = model.parent / match.group(1)
    assert module.is_file(), module
    generated = module.read_text()
    for function in re.findall(r"\b" + re.escape(name) + r"::(\w+)\(", registry_text):
        assert re.search(r"pub fn " + re.escape(function) + r"\s*\(", generated), function
assert '"rewrite-lhs" => Some(rewrite_lhs::rewrite_lhs_manifest())' in registry_text
assert 'pub mod rewrite_rule;' in model_text
print("Trinity graph manifest registry paths and functions resolve")

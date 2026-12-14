import tomllib
from pathlib import Path
root = Path.cwd()
workspace = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx"
manifest = workspace / "🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml"
doc = tomllib.loads(manifest.read_text())
ws = tomllib.loads((workspace / "Cargo.toml").read_text())
relative = manifest.parent.relative_to(workspace).as_posix()
name = "semio-s-artifact-stdio-xlsx-base-snapshot-model"
assert doc["package"]["name"] == name
assert (manifest.parent / doc["package"]["workspace"]).resolve() == workspace
assert ws["workspace"]["members"].count(relative) == 1
assert ws["workspace"]["dependencies"][name]["path"] == relative
assert (manifest.parent / doc["lib"]["path"]).is_file()
for dependency, entry in doc["dependencies"].items():
    if entry.get("workspace"):
        entry = ws["workspace"]["dependencies"][dependency]
        parent = workspace
    else:
        parent = manifest.parent
    if "path" in entry:
        assert (parent / entry["path"] / "Cargo.toml").resolve().is_file(), dependency
model = tomllib.loads((workspace / "🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📦️packages/🦀️rust/Cargo.toml").read_text())
assert model["dependencies"][name]["workspace"] is True
lock = tomllib.loads((workspace / "Cargo.lock").read_text())
rows = [row for row in lock["package"] if row["name"] == name]
assert len(rows) == 1 and rows[0]["version"] == "0.1.0" and "source" not in rows[0]
assert rows[0]["dependencies"] == sorted(doc["dependencies"])
for dependency in doc["dependencies"]:
    found = [row for row in lock["package"] if row["name"] == dependency]
    assert len(found) == 1 and found[0]["version"] == "0.1.0" and "source" not in found[0], dependency
model_rows = [row for row in lock["package"] if row["name"] == "semio-s-artifact-stdio-xlsx-base-model"]
assert len(model_rows) == 1 and model_rows[0]["dependencies"].count(name) == 1
assert set(doc["dependencies"]).issubset(model_rows[0]["dependencies"])
print("snapshot manifest, workspace, direct paths and exact lock identities: valid")

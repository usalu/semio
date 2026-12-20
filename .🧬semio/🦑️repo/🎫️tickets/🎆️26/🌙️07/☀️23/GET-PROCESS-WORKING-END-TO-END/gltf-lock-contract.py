from pathlib import Path
import json, tomllib
fixture = json.loads(Path(__file__).with_name("gltf-lock-contract.json").read_text())
owner, wrapper = fixture["owner"], fixture["wrapper"]
manifest = tomllib.loads(Path(fixture["manifest"]).read_text())
assert wrapper not in manifest["dependencies"]
workspace = tomllib.loads((Path(fixture["workspace"]) / "Cargo.toml").read_text())
members = [(Path(fixture["workspace"]) / item / "Cargo.toml").resolve() for item in workspace["workspace"]["members"]]
assert any(path.is_file() and tomllib.loads(path.read_text()).get("package", {}).get("name") == wrapper for path in members)
for case in fixture["locks"]:
    path = Path(case["root"]) / "Cargo.lock"
    packages = tomllib.loads(path.read_text())["package"]
    parent = next(row for row in packages if row["name"] == owner)
    assert not any(item.split(" ")[0] == wrapper for item in parent.get("dependencies", [])), path
    assert any(row["name"] == wrapper for row in packages) == case["keepWrapper"], path
print(f"Passed manifest, workspace-member, and {len(fixture['locks'])} lock dependency contracts")

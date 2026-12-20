from pathlib import Path
import json, tomllib
fixture = json.loads(Path(__file__).with_name("publication-lock-contract.json").read_text())
manifest = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/📦️packages/🦀️rust/Cargo.toml")
deps = tomllib.loads(manifest.read_text())["dependencies"]
assert fixture["removed"] not in deps and fixture["required"] in deps
for name in fixture["locks"]:
    path = Path(name)
    rows = tomllib.loads(path.read_text())["package"]
    owner = next(row for row in rows if row["name"] == fixture["owner"])
    dependencies = owner["dependencies"]
    assert fixture["removed"] not in dependencies and fixture["required"] in dependencies, path
    assert any(row["name"] == fixture["required"] for row in rows), path
    assert any(row["name"] == fixture["removed"] for row in rows), path
    assert any(any(item.split(" ")[0] == fixture["removed"] for item in row.get("dependencies", [])) for row in rows), path
print(f"Passed manifest and {len(fixture['locks'])} lock dependency contracts")

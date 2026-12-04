import hashlib
import json
import pathlib
import sys
import tomllib


root = pathlib.Path.cwd()
manifest = pathlib.Path(sys.argv[1])
pins = json.loads(manifest.read_text(encoding="utf-8"))
lock = tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))["package"]

for row in pins["remaining"] + [row for crate in pins["crates"] for row in crate["closure"]]:
    content = (root / row["path"]).read_bytes()
    assert hashlib.sha256(content).hexdigest() == row["sha256"], row["path"]
    if "bytes" in row:
        assert len(content) == row["bytes"], row["path"]

for crate in pins["crates"]:
    package = crate["package"]
    spec = tomllib.loads((root / crate["manifest"]).read_text(encoding="utf-8"))
    dependencies = {
        value.get("package", name) if isinstance(value, dict) else name
        for section in ("dependencies", "dev-dependencies")
        for name, value in spec.get(section, {}).items()
    }
    entry, = [row for row in lock if row["name"] == package]
    assert sorted(dependencies) == crate["dependencies"], package
    assert sorted(dependency.split()[0] for dependency in entry["dependencies"]) == crate["dependencies"], package

laws = [law for crate in pins["crates"] for law in crate["laws"]]
assert pins["uniqueObligations"] == len({law["name"] for law in laws})
assert pins["activeInstances"] == len(laws)
assert pins["assertions"] == sum(law["assertions"] for law in laws)
print(f'Validated {len(pins["crates"])} crates, {len(laws)} law instances, and {pins["assertions"]} assertions.')

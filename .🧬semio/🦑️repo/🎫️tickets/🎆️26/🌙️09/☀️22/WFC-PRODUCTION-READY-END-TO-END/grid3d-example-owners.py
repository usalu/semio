"""🧪 Verify the Grid3D example owner and its dependency direction independently of Rust."""
import json
from pathlib import Path
import re
import sqlite3
import tomllib

fixture = json.loads(Path(__file__).with_suffix(".json").read_text())
root = Path("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d")
members = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["members"]
packages = {}
edges = []
for manifest in root.rglob("Cargo.toml"):
    data = tomllib.loads(manifest.read_text())
    if "package" not in data:
        continue
    name = data["package"]["name"]
    packages[name] = (manifest, data)
    edges.extend((name, dependency) for key in ("dependencies", "dev-dependencies")
                 for dependency in data.get(key, {}))

snapshot = fixture["snapshot"]
examples = fixture["examples"]
example_manifest, example_package = packages[examples]
assert example_manifest.parent.relative_to(root).as_posix() in members
example_root = (example_manifest.parent / example_package["lib"]["path"]).resolve()
source = example_root.read_text()
modules = {module: file for file, module in re.findall(r'#\[path = "([^"]+)"\]\s*pub mod (\w+);', source)}
roster, = re.findall(r'vec!\[(.*)\]', source)
ordered = []
for module in re.findall(r'(\w+)::source\(\)', roster):
    example = (example_root.parent / modules[module]).read_text()
    slug, = re.findall(r'pub const ID: &str = "([^"]+)";', example)
    ordered.append(slug)
assert ordered == fixture["orderedSlugs"]

with sqlite3.connect(":memory:") as connection:
    connection.execute("CREATE TABLE dependencies (owner, target, PRIMARY KEY (owner, target))")
    connection.executemany("INSERT OR IGNORE INTO dependencies VALUES (?, ?)", edges)
    actual = [row[0] for row in connection.execute(
        "SELECT owner FROM dependencies WHERE target = ? ORDER BY owner", (examples,))]
    assert actual == sorted(fixture["consumers"]), actual
    reachable = """WITH RECURSIVE reach(target) AS (
        SELECT target FROM dependencies WHERE owner = ?
        UNION SELECT dependencies.target FROM dependencies JOIN reach ON dependencies.owner = reach.target
    ) SELECT EXISTS (SELECT 1 FROM reach WHERE target = ?)"""
    assert connection.execute(reachable, (examples, snapshot)).fetchone() == (1,)
    assert connection.execute(reachable, (snapshot, examples)).fetchone() == (0,)
print("Grid3D example roster, member and SQLite dependency checks passed.")

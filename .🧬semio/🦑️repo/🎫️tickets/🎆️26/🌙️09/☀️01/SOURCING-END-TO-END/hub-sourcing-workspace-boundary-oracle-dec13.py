import json
import sqlite3
import tomllib
from pathlib import Path

root = Path.cwd()
hub = root / "🌎️hub"
case = json.loads((Path(__file__).parent / "hub-sourcing-workspace-boundary-dec13.json").read_text())
assert case["version"] == 1
inner_root = hub / case["owner"]
outer = tomllib.loads((hub / "Cargo.toml").read_text())["workspace"]
inner = tomllib.loads((inner_root / "Cargo.toml").read_text())["workspace"]
db = sqlite3.connect(":memory:")
db.execute("create table members(scope text, path text)")
db.executemany("insert into members values ('outer', ?)", [(value,) for value in outer["members"]])
db.executemany("insert into members values ('inner', ?)", [(value,) for value in inner["members"]])
assert case["owner"] in outer["exclude"], "nested owner not excluded by outer workspace"
for row in case["members"]:
    manifest = inner_root / row["path"] / "Cargo.toml"
    package = tomllib.loads(manifest.read_text())["package"]
    assert package["name"] == row["name"], row
    assert (manifest.parent / package["workspace"]).resolve() == inner_root.resolve(), row
    assert db.execute("select count(*) from members where scope='inner' and path=?", (row["path"],)).fetchone()[0] == 1, row
    assert db.execute("select count(*) from members where scope='outer' and path=?", (case["owner"] + "/" + row["path"],)).fetchone()[0] == 0, row
for name in case["hubDependencies"]:
    row = next(item for item in case["members"] if item["name"] == name)
    assert outer["dependencies"][name]["path"] == case["owner"] + "/" + row["path"], name
registry = json.loads((root / "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json").read_text())
selected = [row for row in registry if row.get("pluginId") == case["plugin"]]
component = next(row for row in case["members"] if row["name"] == case["component"])
assert len(selected) == 1 and selected[0]["packageName"] == case["component"]
assert selected[0]["cratePath"] == "🌎️hub/" + case["owner"] + "/" + component["path"]
source = (hub / "🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts").read_text()
assert 'pluginId: "sourcing", cargoPackage: "' + case["component"] + '"' in source
print(f"independent TOML and SQLite matched {len(case['members'])} nested Sourcing package owners and the real selected component")
db.close()

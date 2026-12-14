import json
import sqlite3
import tomllib
from pathlib import Path

root = Path.cwd()
ticket = Path(__file__).parent
xlsx = root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx"
cases = json.loads((ticket / "hub-xlsx-workspace-wiring-dec13.json").read_text())
assert cases["version"] == 1
workspace = tomllib.loads((xlsx / "Cargo.toml").read_text())["workspace"]
db = sqlite3.connect(":memory:")
db.execute("create table members(path text)")
db.executemany("insert into members values (?)", [(member,) for member in workspace["members"]])
for case in cases["cases"]:
    manifest = xlsx / case["member"] / "Cargo.toml"
    owner = tomllib.loads(manifest.read_text())
    consumer = tomllib.loads((xlsx / case["consumer"]).read_text())
    assert owner["package"]["name"] == case["package"], case["id"]
    assert (manifest.parent / owner["package"]["workspace"]).resolve() == xlsx.resolve(), case["id"]
    assert consumer["dependencies"][case["package"]]["workspace"] is True, case["id"]
    assert case["symbol"] in (xlsx / case["source"]).read_text(), case["id"]
    count = db.execute("select count(*) from members where path = ?", (case["member"],)).fetchone()[0]
    dependency = workspace.get("dependencies", {}).get(case["package"], {}).get("path")
    assert count == 1 and dependency == case["member"], (case["id"], count, dependency)
print(f"independent TOML and SQLite matched {len(cases['cases'])} exact XLSX workspace owner(s)")
db.close()

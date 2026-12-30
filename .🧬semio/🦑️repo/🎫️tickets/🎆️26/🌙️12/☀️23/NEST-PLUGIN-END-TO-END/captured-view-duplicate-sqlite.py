from pathlib import Path
import json
import sqlite3

root = Path.cwd() / "🧰️framework/🔨️modules/⏯️tool-run/📊️progress/🪟️presentation"
schema = json.loads((root / "🧬️schema/🔣️.json").read_text())
fixture = json.loads((root / "🧪️tests/🧫️fixtures/🔣️.json").read_text())
axes = fixture["duplicateDeniedAxes"]
assert "duplicateDeniedAxes" in schema["required"]
assert axes == schema["properties"]["duplicateDeniedAxes"]["const"]
with sqlite3.connect(":memory:") as db:
    db.execute("create table funding(axis text, items integer, bytes integer, depth integer)")
    db.executemany("insert into funding values (?,?,?,?)", [("items",0,64,1),("copy",1,0,1),("depth",1,64,0),("funded",1,64,1)])
    denied = [r[0] for r in db.execute("select axis from funding where items < 1 or bytes < 64 or depth < 1 order by rowid")]
    assert denied == axes
    assert db.execute("select count(*) from funding where items >= 1 and bytes >= 64 and depth >= 1").fetchone()[0] == 1
print("Three denied-grant axes and one funded case agree with SQLite")

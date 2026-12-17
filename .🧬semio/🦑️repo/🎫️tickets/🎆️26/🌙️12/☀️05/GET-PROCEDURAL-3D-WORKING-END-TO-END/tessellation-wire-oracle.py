from pathlib import Path
import json
import sqlite3

root = Path(__file__).resolve().parents[7]
fixture = root / "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/📨️response-wire/🧪️response-wire.json"
law = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
vertices, positions, total = db.execute("with recursive v(i) as (select 0 union all select i+1 from v where i+1 < ?) select count(*), count(*)*3, sum(i) from v", (law["triangles"]*3,)).fetchone()
assert (vertices, positions, total) == (law["vertices"], law["positionValues"], law["indexSum"])
print("SQLite verified the mesh fixture")

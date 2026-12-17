"""🔬️ Check response-only admission boundaries with SQLite."""
import json
import sqlite3
from pathlib import Path

fixture = Path("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/flow-wire-contract.json")
row = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
db.execute("create table limits (tool text primary key, maximum integer)")
db.executemany("insert into limits values (?, ?)", [(tool, row["responseBytes"]) for tool in row["response"]] + [(tool, row["controlBytes"]) for tool in row["control"]])
actual = db.execute("select tool from limits where ? <= maximum order by tool", (row["largeResponseBytes"],)).fetchall()
assert [item[0] for item in actual] == sorted(row["response"])
assert db.execute("select count(*) from limits where ? > maximum", (row["responseBytes"] + 1,)).fetchone()[0] == 5
print("SQLite flow wire boundary oracle passed")

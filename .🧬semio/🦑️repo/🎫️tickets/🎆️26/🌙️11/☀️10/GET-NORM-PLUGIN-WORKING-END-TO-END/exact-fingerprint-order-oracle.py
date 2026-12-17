import json
import pathlib
import sqlite3

path = pathlib.Path("🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🎯️exact/🧪️tests/🧫️fixtures/fingerprint-order.json")
db = sqlite3.connect(":memory:")
rows = json.loads(path.read_text())
for row in rows:
    listed, law = db.execute("select (?=0 or ?>2), (?=0 or ?>4)", (row["failureAt"],) * 4).fetchone()
    assert row["calls"] == ["cargo"] + (["list"] if listed else []) + (["law"] if law else [])
print(f"{len(rows)} exact fingerprint ordering laws passed")

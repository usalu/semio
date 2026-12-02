import json
import sqlite3
from pathlib import Path

fixture = Path(__file__).with_name("registry-cache-fixture.json")
rows = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
db.execute("create table cache(generation integer, node_hash integer, value real)")
db.execute("insert into cache values(?, ?, ?)", (100, rows["nodeHash"], rows["oldValue"]))
for row in rows["cases"]:
    found = db.execute("select value from cache where generation = ? and node_hash = ?", (100 + row["generationDelta"], rows["nodeHash"])).fetchone()
    assert (found is not None) == row["expectedCached"]
print("registry cache oracle: passed")

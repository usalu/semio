import json
import sqlite3
from pathlib import Path

path = Path("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export-tool-job/🧪️tests/retained-backing.json")
rows = json.loads(path.read_text())
db = sqlite3.connect(":memory:")
for row in rows:
    target, limit = row["target"], row["limit"]
    initial, capacity = row.get("initialCapacity", 0), row["capacity"]
    cancelled = int(row.get("cancel", False))
    actual = db.execute("SELECT CASE WHEN ? > ? THEN -1 WHEN ? >= ? THEN 1 WHEN ? != 0 THEN -1 WHEN ? != 0 OR ? < ? THEN 0 ELSE 1 END", (target, limit, initial, target, initial, cancelled, capacity, target)).fetchone()[0]
    expected = -1 if row.get("refused") else int(row["accepted"])
    assert actual == expected, row
db.close()
print(f"sqlite retained backing oracle: {len(rows)} cases passed")

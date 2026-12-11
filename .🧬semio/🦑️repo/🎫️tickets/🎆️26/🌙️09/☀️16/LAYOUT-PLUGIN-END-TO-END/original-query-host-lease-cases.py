"""🧪 Check bounded trusted actor admission cases with an independent SQLite oracle."""
import json
from pathlib import Path
import sqlite3

rows = json.loads(Path(__file__).with_suffix(".json").read_text())
db = sqlite3.connect(":memory:")
for row in rows:
    actual = db.execute("select case when ? then 'yield' when ? < 1 or ? > 256 then 'refuse' when ? < 256 then 'yield' else 'admit' end", (row["cancelled"], row["length"], row["length"], row["capacity"])).fetchone()[0]
    assert actual == row["expected"], (row, actual)
print(f"SQLite checked {len(rows)} host actor admission cases")

from pathlib import Path
import json
import sqlite3

cases = json.loads(Path(__file__).with_name("spatial-fit-interval.json").read_text())
db = sqlite3.connect(":memory:")
for case in cases:
    result = db.execute("SELECT CASE WHEN ? < 0 OR ? - (? - ?) > 0.000001 THEN NULL ELSE max(?, ? - ?) END", (case["size"], case["min"], case["max"], case["size"], case["min"], case["max"], case["size"])).fetchone()[0]
    assert result == case["expected"], (case, result)
print(f"SQLite validated {len(cases)} interval cases")

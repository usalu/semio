"""🧮️ Verify layout requests for the pointer route against a relational case model."""
from pathlib import Path
import json
import sqlite3

cases = json.loads(Path(__file__).with_name("pdf-pointer-layout-cases.json").read_text(encoding="utf-8"))
query = """
SELECT CASE
  WHEN ?2 IN ('canvasPointerMove', 'canvasPointerUp') AND NOT ?4 THEN 0
  WHEN ?2 <> 'canvasPointerDown' AND ?5 THEN 0
  WHEN ?6 THEN 0
  WHEN ?3 IN ('text','crop','ink') THEN 1
  WHEN ?2 = 'canvasPointerMove' THEN 0
  ELSE 1
END
"""
with sqlite3.connect(":memory:") as db:
    for case in cases:
        assert db.execute(query, case[:-1]).fetchone()[0] == case[-1], case[0]
print(f"{len(cases)} pointer layout routes passed with an independent SQLite decision")

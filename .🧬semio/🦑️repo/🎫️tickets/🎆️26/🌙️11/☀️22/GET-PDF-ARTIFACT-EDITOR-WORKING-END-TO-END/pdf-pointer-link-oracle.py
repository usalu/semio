"""🔗️ Check modifier-link decisions independently of pointer dispatch."""
from pathlib import Path
import json
import sqlite3

cases = json.loads(Path(__file__).with_name("pdf-pointer-link-cases.json").read_text(encoding="utf-8"))
query = """
SELECT ?3 = 'canvasPointerDown' AND (?4 IN ('', 'text', 'presenting')) AND ?5 AND ?6 = 0 AND ?7,
       CASE WHEN ?3 = 'canvasPointerMove' THEN 0 ELSE 1 END
"""
with sqlite3.connect(":memory:") as db:
    for case in cases:
        follows, sheet_count = db.execute(query, case[:-2]).fetchone()
        assert bool(follows) == case[-2] and sheet_count == case[-1], case[0]
print(f"{len(cases)} pointer link routes passed with an independent SQLite decision")

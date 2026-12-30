"""🧊️ Compare completion-ordered and publication-ordered revision selection."""
from pathlib import Path
import json
import sqlite3

cases = json.loads(Path(__file__).with_name("core-cache-overlap.cases.json").read_text())
db = sqlite3.connect(":memory:")
q = """
WITH accepted(label, published) AS (VALUES ('old', 1), ('new', 2)),
completed(label, finished) AS (SELECT value, key FROM json_each(?))
SELECT (SELECT label FROM completed ORDER BY finished DESC LIMIT 1),
       (SELECT label FROM accepted ORDER BY published DESC LIMIT 1)
"""
for case in cases:
    values = db.execute(q, [json.dumps(case["finish"])]).fetchone()
    assert values == (case["existingRetained"], case["desiredRetained"]), case["name"]
print(f"{len(cases)} independent SQLite revision-order cases passed")

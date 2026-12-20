"""🧮 Independently evaluate grant-sidecar projection using SQLite JSON."""
import json
import sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name("🔣️.json").read_text(encoding="utf-8"))
query = """
WITH x AS (SELECT json(?) g, json(?) l, ? modified, ? now)
SELECT CASE WHEN modified < json_extract(g,'$.admittedAtMs') OR modified > now
    OR now > 9007199254740991
    OR (json_type(l,'$.priority') IS NOT NULL AND json_extract(g,'$.priority') != 'batch')
    OR (json_type(l,'$.servingSinceMs') IS NOT NULL AND
        (json_extract(l,'$.servingSinceMs') < json_extract(g,'$.admittedAtMs')
         OR json_extract(l,'$.servingSinceMs') > modified
         OR json_extract(g,'$.operation') != 'interactive-service'))
    THEN g ELSE json_patch(g, CASE WHEN json_type(l,'$.servingSinceMs') IS NOT NULL AND
        (json_type(g,'$.rebuildBookedAtMs') IS NOT NULL OR json_extract(g,'$.phase') = 'rebuild'
         OR json_type(g,'$.lentSinceMs') IS NOT NULL)
        THEN json_remove(l,'$.servingSinceMs') ELSE l END) END FROM x
"""
with sqlite3.connect(":memory:") as db:
    for case in cases:
        result = db.execute(query, (json.dumps(case["grant"]), json.dumps(case["ladder"]), case["modified"], case["now"])).fetchone()[0]
        assert json.loads(result) == case["expected"], case["id"]
print(f"{len(cases)} ladder projection cases passed with SQLite")

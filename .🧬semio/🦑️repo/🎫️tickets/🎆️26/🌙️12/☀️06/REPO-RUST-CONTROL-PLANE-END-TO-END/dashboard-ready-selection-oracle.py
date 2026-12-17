"""🔗 Independently select the visible exact action or its session owner with SQLite."""
from pathlib import Path
import json
import sqlite3

data = json.loads(Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🔬️unit/🔗️open-ready/ready-selection.json').read_text())
query = """
WITH rows AS (
  SELECT key AS position, json_extract(value, '$[0]') AS kind,
    json_extract(value, '$[1]') AS session_id
  FROM json_each(?1)
)
SELECT kind, session_id FROM rows
WHERE session_id = ?3 AND (kind = ?2 OR (kind = 'session' AND ?2 = 'open_ready'))
ORDER BY kind <> ?2, position LIMIT 1
"""
with sqlite3.connect(":memory:") as database:
    for case in data["cases"]:
        kind, session_id = case["selected"]
        row = database.execute(query, (json.dumps(case["rows"]), kind, session_id)).fetchone()
        assert (list(row) if row is not None else None) == case["expected"], case["name"]
        print(case["name"])

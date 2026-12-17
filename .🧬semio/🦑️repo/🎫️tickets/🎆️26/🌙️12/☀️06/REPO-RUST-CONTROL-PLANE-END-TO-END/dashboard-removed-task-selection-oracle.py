"""🧾 Derive selection after an Overview history-removal event using SQLite."""
from pathlib import Path
import json
import sqlite3

fixture = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🔬️unit/🖼️window-focus-and-sessions/removed-task-selection.json")
query = """
WITH available(session_id) AS (
  SELECT value FROM json_each('["api","worker"]') WHERE value <> ?2
)
SELECT
  (SELECT session_id FROM available WHERE session_id = ?1),
  CASE ?3
    WHEN 'down' THEN (SELECT session_id FROM available ORDER BY session_id LIMIT 1)
    WHEN 'filter' THEN (SELECT session_id FROM available ORDER BY session_id LIMIT 1)
    WHEN 'click' THEN (SELECT session_id FROM available WHERE session_id = 'worker')
  END
"""
with sqlite3.connect(":memory:") as database:
    for case in json.loads(fixture.read_text())["cases"]:
        selected, next_selected = database.execute(query, (case["selected"][1], case["removed"], case.get("navigate"))).fetchone()
        assert selected == case["expected"], case["name"]
        assert next_selected == case.get("expectedAfterNavigation"), case["name"]
        print(case["name"])

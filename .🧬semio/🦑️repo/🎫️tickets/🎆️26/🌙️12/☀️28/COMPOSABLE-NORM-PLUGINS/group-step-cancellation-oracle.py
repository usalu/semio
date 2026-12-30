"""🧮️ Checks the neutral group cancellation vectors with SQLite."""

import json
import sqlite3
import sys
from pathlib import Path

QUERY = """
WITH steps AS (
  SELECT key AS id, value ->> '$[0]' AS outcome FROM json_each(?)
), stop AS (
  SELECT min(id) AS id FROM steps WHERE outcome = 'cancelled'
), visited AS (
  SELECT steps.* FROM steps, stop WHERE steps.id <= stop.id
)
SELECT count(*) FILTER (WHERE outcome IN ('loaded', 'already-loaded', 'failed-after-commit')),
       min(id) FILTER (WHERE outcome = 'failed-after-commit'),
       (SELECT id FROM stop)
FROM visited
"""

cases = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
checked = 0
with sqlite3.connect(":memory:") as database:
    for case in cases:
        steps = case["steps"]
        if not any(group == ["cancelled"] for group in steps):
            continue
        completed, cleanup_failed, cancelled = database.execute(QUERY, (json.dumps(steps),)).fetchone()
        actual = {
            "completed": completed,
            "total": len(steps),
            "outcome": "cancelled" if cleanup_failed is None else "failed",
            "pluginId": str(cancelled if cleanup_failed is None else cleanup_failed),
        }
        assert actual == case["expected"], case["name"]
        assert list(range(cancelled + 1)) == case["calls"], case["name"]
        assert case["waits"] == [], case["name"]
        checked += 1
assert checked >= 2
print(f"Verified {checked} cancellation vectors with SQLite.")

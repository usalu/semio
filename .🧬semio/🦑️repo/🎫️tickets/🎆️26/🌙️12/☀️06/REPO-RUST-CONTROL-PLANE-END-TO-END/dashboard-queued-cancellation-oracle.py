"""🛑 Derive queued-start settlement and process-control messages with SQLite."""
from pathlib import Path
import json
import sqlite3

fixture = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🔬️unit/🖼️window-focus-and-sessions/queued-cancellation.json")
cases = json.loads(fixture.read_text())["cases"]
query = """
WITH RECURSIVE events(at, action) AS (
  SELECT key + 1, value FROM json_each(?1)
), state(step, queued, owned, ended, sent_stop, wire) AS (
  SELECT 0, ?2 = 'queued', ?2 = 'running', 0, 0, NULL
  UNION ALL
  SELECT at, 0, owned, ended OR queued, sent_stop OR (owned AND action = 'stop'),
    CASE
      WHEN owned AND action = 'stop' AND NOT sent_stop THEN 'guarded_stop'
      WHEN owned AND action = 'kill' THEN 'kill'
    END
  FROM state JOIN events ON step + 1 = at
)
SELECT ended, wire FROM state WHERE step > 0 ORDER BY step
"""
with sqlite3.connect(":memory:") as database:
    for case in cases:
        state = database.execute(query, (json.dumps(case["actions"]), case["initial"])).fetchall()
        assert bool(state[-1][0]) == case["settled"], case["name"]
        assert [wire for _, wire in state if wire] == case["wire"], case["name"]
        print(case["name"])

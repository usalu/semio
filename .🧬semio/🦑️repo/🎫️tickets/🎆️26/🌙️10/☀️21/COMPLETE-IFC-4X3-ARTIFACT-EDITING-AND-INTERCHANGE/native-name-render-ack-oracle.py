import json
from pathlib import Path
import sqlite3

rows = json.loads(Path(__file__).with_name("native-name-render-ack-cases.json").read_text())
query = """
WITH RECURSIVE events AS (
  SELECT key AS ordinal, value AS action FROM json_each(?)
), trace(ordinal, state, accepted) AS (
  VALUES (-1, 0, 0)
  UNION ALL
  SELECT events.ordinal,
    CASE
      WHEN events.action = 'capture' THEN 1
      WHEN events.action IN ('replace','close','away','back') THEN 0
      WHEN events.action = 'admit' AND trace.state = 1 THEN 2
      WHEN events.action = 'present' AND trace.state = 2 THEN 3
      WHEN events.action = 'ack' AND trace.state = 3 THEN 4
      WHEN events.action = 'take' AND trace.state = 4 THEN 5
      ELSE trace.state
    END,
    CASE events.action
      WHEN 'take' THEN trace.state = 4
      WHEN 'foreignTake' THEN 0
      ELSE trace.accepted
    END
  FROM trace JOIN events ON events.ordinal = trace.ordinal + 1
)
SELECT accepted FROM trace ORDER BY ordinal DESC LIMIT 1
"""
with sqlite3.connect(":memory:") as connection:
    for row in rows:
        (accepted,) = connection.execute(query, (json.dumps(row["actions"]),)).fetchone()
        assert bool(accepted) == row["accept"], row["id"]
print(json.dumps({"sqlite": sqlite3.sqlite_version, "cases": len(rows)}))

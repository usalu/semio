"""🧪 Check the pause scenarios against SQLite interval arithmetic."""
import json
from pathlib import Path
import sqlite3

fixture = json.loads(Path(__file__).with_name("🧫️.json").read_bytes())
query = """
WITH spans AS (
  SELECT value ->> 'suspendedAtMs' AS start,
    MAX(0, MIN(:at, COALESCE(value ->> 'resumedAtMs', :at))
      - MAX(:lastSeen, value ->> 'suspendedAtMs')) AS overlap
  FROM json_each(:intervals)
), history AS (
  SELECT start, overlap, COALESCE(SUM(overlap) OVER (
    ORDER BY start ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING
  ), 0) AS older
  FROM spans
)
SELECT :at - :lastSeen - COALESCE(SUM(CASE
  WHEN start - :lastSeen - older < :timeout THEN overlap
END), 0)
FROM history
"""


def elapsed(db, row, timeout):
    pause = row.get("pause")
    intervals = [] if not pause or row.get("cancelled") else [*pause.get("history", []), pause]
    arguments = dict(at=row["at"], intervals=json.dumps(intervals),
                     lastSeen=fixture["lastSeen"], timeout=timeout)
    return db.execute(query, arguments).fetchone()[0]


with sqlite3.connect(":memory:") as db:
    for row in fixture["cases"]:
        assert (elapsed(db, row, fixture["timeout"]) >= fixture["timeout"]) == row["lost"], row["name"]
    silence = fixture["lock"]["silence"]
    for row in fixture["lock"]["cases"]:
        action = "take" if row.get("locked") else "silent" if elapsed(db, row, silence + 1) > silence else "wait"
        assert action == row["action"], row["name"]
print(f"SQLite verified {len(fixture['cases'])} heartbeat scenarios and {len(fixture['lock']['cases'])} lock scenarios")

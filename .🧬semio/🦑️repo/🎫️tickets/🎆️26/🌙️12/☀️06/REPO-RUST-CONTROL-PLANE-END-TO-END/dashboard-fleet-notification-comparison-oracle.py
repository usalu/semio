"""🪞️ Verify Fleet publication delivery and comparison reuse with SQLite."""

import json
import sqlite3
from pathlib import Path


FIXTURE = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🌀️control-plane/fleet-notification-comparison.json")
QUERY = """
WITH watches AS (
  SELECT seq, previous, heartbeat, same
  FROM input
), compared AS (
  SELECT *,
    max(CASE WHEN previous IS NOT NULL AND NOT heartbeat THEN seq END)
      OVER (ORDER BY seq ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) AS after_comparison
  FROM watches
), decisions AS (
  SELECT seq, previous IS NULL OR heartbeat OR NOT same AS deliver,
         (SELECT previous FROM watches WHERE seq = compared.after_comparison) AS previous_compared
  FROM compared
)
SELECT deliver, previous_compared FROM decisions ORDER BY seq
"""

if __name__ == "__main__":
    fixture = json.loads(FIXTURE.read_text(encoding="utf-8"))
    watches = fixture["watches"]
    with sqlite3.connect(":memory:") as database:
        database.execute("CREATE TABLE input(seq INTEGER, previous TEXT, heartbeat INTEGER, same INTEGER)")
        database.executemany(
            "INSERT INTO input VALUES (?, ?, ?, ?)",
            [(seq, watch["previous"], watch["heartbeat"], fixture["histories"].get(watch["previous"]))
             for seq, watch in enumerate(watches)],
        )
        actual = database.execute(QUERY).fetchall()
    assert actual == [(watch["deliver"], watch["compared"]) for watch in watches], actual
    names = [name for _, name in actual]
    distinct_comparisons = sum(name is not None and (i == 0 or name != names[i - 1]) for i, name in enumerate(names))
    print(f"SQLite verified {len(watches)} watch decisions and {distinct_comparisons} shared content comparisons")

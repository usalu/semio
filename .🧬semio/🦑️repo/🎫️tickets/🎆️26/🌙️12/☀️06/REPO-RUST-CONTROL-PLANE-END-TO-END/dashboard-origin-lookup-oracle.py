"""🔎️ Verify Fleet origin lookup across snapshot replacements with SQLite."""

import json
import sqlite3
from pathlib import Path


FIXTURE = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/📊️fleet/origin-lookup.json")
OUT_OF_ORDER = """
SELECT EXISTS (
    SELECT 1 FROM (
        SELECT name, lag(name) OVER (ORDER BY position) AS previous
        FROM origins
    ) WHERE name < previous
)
"""

if __name__ == "__main__":
    cases = json.loads(FIXTURE.read_text(encoding="utf-8"))
    with sqlite3.connect(":memory:") as database:
        database.execute("CREATE TABLE origins (position INTEGER PRIMARY KEY, name TEXT NOT NULL)")
        database.execute("CREATE INDEX named_origin ON origins(name, position)")
        for case in cases:
            database.execute("DELETE FROM origins")
            database.executemany("INSERT INTO origins VALUES (?, ?)", enumerate(case["rows"] or []))
            needed, = database.execute(OUT_OF_ORDER).fetchone()
            assert bool(needed) == case["indexed"], case["name"]
            for name, position in case["positions"].items():
                match = database.execute(
                    "SELECT position FROM origins WHERE name = ? ORDER BY position LIMIT 1", (name,)
                ).fetchone()
                assert (match[0] if match else None) == position, (case["name"], name)
    count = sum(len(case["positions"]) for case in cases)
    print(f"SQLite verified {count} origin lookups across {len(cases)} Fleet updates")

"""🧮 Validate the dashboard task filter vectors with SQLite."""
from pathlib import Path
import json
import sqlite3

fixture = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal/🧪️tests/🔬️unit/🧫️task-status-filter.json")
cases = json.loads(fixture.read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as database:
    database.executescript("""
        CREATE TABLE overview(id TEXT, status TEXT, worker TEXT, ready INTEGER, stale INTEGER);
        CREATE VIEW display AS
            SELECT id, worker, CASE WHEN status = 'running' AND ready THEN 'ready'
                                    WHEN status = 'running' AND stale THEN 'unobserved'
                                    ELSE status END AS status
              FROM overview;
    """)
    database.executemany("INSERT INTO overview VALUES (?, ?, ?, ?, ?)", (
        (row["id"], row["status"], row.get("worker"), row.get("ready"), row.get("stale"))
        for row in cases["sessions"] + cases["jobs"]
    ))
    for case in cases["queries"]:
        terms = json.dumps(case["text"].lower().split())
        observed = database.execute("""
            SELECT id FROM display WHERE NOT EXISTS (
                 SELECT 1 FROM json_each(?) WHERE NOT IFNULL(CASE
                     WHEN value LIKE 'status=%' THEN status = substr(value, 8)
                     WHEN value LIKE 'worker=%' THEN worker = substr(value, 8)
                     ELSE instr(display.id, value) > 0
                 END, 0)
            ) ORDER BY id
        """, (terms,)).fetchall()
        assert [row[0] for row in observed] == case["ids"], (case, observed)
print(f"SQLite {sqlite3.sqlite_version}: {len(cases['queries'])} matching result sets")

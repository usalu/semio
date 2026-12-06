"""📊 Check the portable Fleet refresh vectors with SQLite JSON and window functions."""
import sqlite3
from pathlib import Path

fixture, = Path.cwd().glob("🧰*/🛍*/🦑*/🔨*/🎛*dashboard/📊*fleet/🧪*tests/🔬*unit/row-refresh.json")
db = sqlite3.connect(":memory:")
rows = db.execute("""
WITH edits AS (
 SELECT key AS step, value AS v, value ->> '$.file' AS file FROM json_each(?)
), observed AS (
 SELECT e.*,
   (SELECT a.v FROM edits a WHERE a.step <= e.step AND a.file = 'addresses.json' ORDER BY a.step DESC LIMIT 1) AS address,
   coalesce((SELECT r.v ->> '$.record.platform' FROM edits r WHERE r.step <= e.step AND r.file = 'ready.json' ORDER BY r.step DESC LIMIT 1), 'macos') AS platform
 FROM edits e
), transitions AS (
 SELECT *, lag(platform, 1, 'macos') OVER (ORDER BY step) AS previous FROM observed
)
SELECT step, (CASE WHEN address ->> '$.record.advertise.enabled' THEN 'ok' ELSE 'warning' END) = (v ->> '$.host'),
       json_array_length(address, '$.record.advertise.duplicates') = (v ->> '$.duplicates'),
       (file LIKE 'metrics/%' OR platform <> previous) = (v ->> '$.ringsRead')
FROM transitions ORDER BY step
""", (fixture.read_text(),)).fetchall()
assert rows and all(all(row[1:]) for row in rows), rows
print(f"{len(rows)} transitions match independent SQLite evaluation")

memory_fixture = fixture.with_name("memory-refresh.json")
for step, equal in db.execute("""
WITH inputs AS (
    SELECT key, value ->> '$.record.host.totalMegabytes' AS total,
        value ->> '$.record.host.availableMegabytes' AS available, value ->> '$.percent' AS expected
    FROM json_each(?)
)
SELECT key, (CASE WHEN total > 0 THEN min(100.0,max(0.0,100.0*(total-available)/total)) END) IS expected FROM inputs
""", (memory_fixture.read_text(),)):
    assert equal, step
print("Memory fallback values match SQLite")

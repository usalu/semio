"""🧪️ Independently compute the admitted close event sequence with SQLite."""
import json
from pathlib import Path
import sqlite3

law = json.loads(Path(__file__).with_name("shard-close-once.json").read_text())
with sqlite3.connect(":memory:") as database:
    database.execute("CREATE TABLE replies (ordinal INTEGER, status TEXT)")
    database.executemany("INSERT INTO replies VALUES (?, ?)", enumerate(law["statuses"]))
    rows = database.execute("SELECT CASE WHEN ordinal = 0 THEN 'instance-close' ELSE NULL END FROM replies ORDER BY ordinal").fetchall()
    assert [[event] if event else [] for (event,) in rows] == law["events"]
    ack = database.execute("SELECT CASE WHEN ordinal = 0 THEN 'instance-lifecycle-ack' ELSE NULL END FROM replies ORDER BY ordinal").fetchall()
    assert [[event] if event else [] for (event,) in ack] == law["ackEvents"]
    assert database.execute("SELECT COUNT(*) FROM replies WHERE status NOT IN ('idle','more-work','checkpoint-ready')").fetchone()[0] == 0
print(f"SQLite close and acknowledgement event oracle: {len(rows) + len(ack)} turns passed")

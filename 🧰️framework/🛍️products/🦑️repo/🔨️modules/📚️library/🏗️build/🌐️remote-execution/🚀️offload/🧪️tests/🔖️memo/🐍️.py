import json
import sqlite3
from pathlib import Path

rows = json.loads((Path(__file__).parent / "cases.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table cases (reason text, linked integer, expected integer)")
db.executemany("insert into cases values (?, ?, ?)", [(r["reason"], r["linked"], r["declined"]) for r in rows])
for reason, linked, expected, actual in db.execute("select reason, linked, expected, not (linked and reason in ('queue-timeout', 'no-idle-machine', 'worker-policy')) from cases"):
    assert bool(expected) == bool(actual), (reason, linked, expected, actual)
print(f"SQLite validated {len(rows)} placement vectors")

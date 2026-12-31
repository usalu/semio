"""🔌 Verify hosted contribution recipients using an independent SQLite query."""
import json
import sqlite3
import sys
from pathlib import Path


fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))["hosted"]
with sqlite3.connect(":memory:") as database:
    database.execute("CREATE TABLE mounts(slot TEXT PRIMARY KEY, instance INTEGER, parent INTEGER, current_handle INTEGER)")
    database.executemany("INSERT INTO mounts VALUES (:slot, :instance, :parent, :currentHandle)", fixture["mounts"])
    accepted = [row[0] for row in database.execute(
        "SELECT instance FROM mounts WHERE parent = ? AND current_handle ORDER BY instance",
        (fixture["parentInstance"],),
    )]
    assert accepted == fixture["expectedInstances"], accepted
print(f"SQLite verified {len(fixture['mounts'])} hosted contribution receivers")

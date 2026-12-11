"""🔎️ SQLite oracle for the neutral retained-panel window fixture."""
import json
import sqlite3
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("retained-panel-oracle.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE rows (id INTEGER PRIMARY KEY)")
db.executemany("INSERT INTO rows VALUES (?)", ((i,) for i in range(max(frame["total"] for frame in fixture["frames"]))))
for frame in fixture["frames"]:
    ids = [row[0] for row in db.execute("SELECT id FROM rows WHERE id >= ? AND id < min(?, ?) ORDER BY id", (frame["offset"], frame["offset"] + frame["rows"], frame["total"]))]
    assert ids == list(range(frame["offset"], min(frame["offset"] + frame["rows"], frame["total"])))
    print({"frame": frame, "count": len(ids), "first": ids[0] if ids else None, "last": ids[-1] if ids else None})
db.close()

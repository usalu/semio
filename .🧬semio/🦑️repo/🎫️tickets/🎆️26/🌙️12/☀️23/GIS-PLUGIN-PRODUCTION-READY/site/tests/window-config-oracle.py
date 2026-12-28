"""🗄️ Independently checks the retained-view coalescing fixture with SQLite."""

import json
from pathlib import Path
import sqlite3

fixture = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/💾️kept-view/🪟️window-configs/🧪️tests/🔣️.json")
case = json.loads(fixture.read_text(encoding="utf-8"))["rapidChanges"]
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE edits(position INTEGER PRIMARY KEY, payload TEXT NOT NULL)")
    db.executemany("INSERT INTO edits(payload) VALUES (?)", ((item,) for item in case["changes"]))
    captures = [
        payload
        for (payload,) in db.execute(
            "SELECT payload FROM edits WHERE position IN "
            "((SELECT MIN(position) FROM edits), (SELECT MAX(position) FROM edits)) ORDER BY position"
        )
    ]
    saved, = db.execute("SELECT payload FROM edits ORDER BY position DESC LIMIT 1").fetchone()
assert captures == case["captures"]
assert saved == case["saved"]
print(f"SQLite verified captures {captures} and retained value {saved!r}")

import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🗑️delete-selection/🧪️tests/🔬️unit/📋️duplicate-ids.json"
data = json.loads(fixture.read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE material (id TEXT PRIMARY KEY)")
    db.executemany("INSERT INTO material VALUES (?)", [(id,) for id in data["materials"]])
    marks = ",".join("?" for _ in data["ids"])
    removed = db.execute(f"DELETE FROM material WHERE id IN ({marks}) RETURNING id", data["ids"]).fetchall()
    remaining = [row[0] for row in db.execute("SELECT id FROM material ORDER BY id")]
    assert len(removed) == data["mutationCount"]
    assert remaining == data["remaining"]
print("SQLite oracle passed")

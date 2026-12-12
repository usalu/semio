import json
import sqlite3
from pathlib import Path

vectors = json.loads(Path(__file__).parent.parent.joinpath("🧫️fixtures","📖️rebooking.json").read_text())
db = sqlite3.connect(":memory:")
for vector in vectors:
    actual = db.execute("SELECT CASE WHEN ? = ? THEN 'rebooking' ELSE 'upgrading' END", (vector["from"], vector["to"])).fetchone()[0]
    assert actual == vector["message"], vector["name"]
print(f"SQLite oracle: {len(vectors)} vectors passed")

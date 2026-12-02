import json
import sqlite3
from pathlib import Path

root = Path.cwd()
fixture = root / "🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🧪️tests/🔣️work-grant.json"
data = json.loads(fixture.read_text(encoding="utf-8-sig"))
db = sqlite3.connect(":memory:")
for group, quote in (("cases", 3), ("innerCases", 11)):
    for row in data[group]:
        actual = bool(db.execute("select ? >= ?", (row["available"], quote)).fetchone()[0])
        assert actual == row["admitted"], row["id"]
print("SQLite oracle verified 4 Work cases")

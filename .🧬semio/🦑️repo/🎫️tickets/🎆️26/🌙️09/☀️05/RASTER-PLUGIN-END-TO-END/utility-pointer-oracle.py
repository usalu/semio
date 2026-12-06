"""🧰 Verify the utility pointer vector against SQLite window selection."""
import json
import sqlite3
from pathlib import Path

fixture = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🧫️fixtures/🧰️utility-pointer/🔣️.json")
case = json.loads(fixture.read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE windows (id TEXT PRIMARY KEY, utility TEXT)")
    db.executemany("INSERT INTO windows VALUES (?, NULL)", [(case["windowId"],), (case["otherWindowId"],)])
    db.execute("UPDATE windows SET utility = ? WHERE id = ?", (case["utilityId"], case["windowId"]))
    result = dict(db.execute("SELECT id, utility FROM windows"))
    assert result == {case["windowId"]: case["utilityId"], case["otherWindowId"]: None}
    assert case["controlId"] == "framework.utility.toggle." + case["utilityId"]
    assert case["action"] == "setActiveUtility"
print(json.dumps(result, sort_keys=True))

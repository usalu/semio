from pathlib import Path
import json
import sqlite3

root = Path.cwd()
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/📥️receiving-progress.json"
law = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
for case in law["cases"]:
    reset = bool(db.execute("select ? > ?", (case["after"], case["before"])).fetchone()[0])
    assert reset == case["reset"], case
assert law["movingPolls"] > law["pollCeiling"]
assert law["wallUs"] == 30000000 and law["pollCeiling"] == 64
print("receiving progress oracle passed")

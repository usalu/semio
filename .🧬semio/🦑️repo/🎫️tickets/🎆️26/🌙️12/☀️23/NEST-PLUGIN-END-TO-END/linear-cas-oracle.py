from pathlib import Path
import json
import sqlite3

root = Path.cwd()
fixture = next(root.glob("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/linear-cas.json"))
f = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE rules (gap REAL, spacing REAL)")
db.execute("INSERT INTO rules VALUES (?, ?)", (f["expectedGap"], f["unrelatedSpacing"]))
def swap(expected, replacement):
    return db.execute("UPDATE rules SET gap = ? WHERE gap = ?", (replacement, expected)).rowcount
assert swap(f["expectedGap"], f["replacementGap"]) == 1
assert db.execute("SELECT gap, spacing FROM rules").fetchone() == (f["replacementGap"], f["unrelatedSpacing"])
assert swap(f["expectedGap"], f["concurrentGap"]) == 0
assert swap(f["replacementGap"], f["expectedGap"]) == 1
assert swap(f["replacementGap"], f["expectedGap"]) == 0
print("SQLite guarded update and inverse passed")

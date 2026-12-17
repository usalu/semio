import json
import sqlite3
from pathlib import Path

root = next(parent for parent in Path(__file__).resolve().parents if (parent / "🧰️framework").is_dir())
fixture = next((root / "🧰️framework").rglob("🧫️palette-hit.json"))
case = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
rows = [(case["paintedId"], case["currentItemId"], case["expectedStaleActivation"]), (case["currentItemId"], case["currentItemId"], case["expectedCurrentActivation"])]
actual = [bool(db.execute("SELECT ? = ?", (painted, current)).fetchone()[0]) for painted, current, expected in rows]
expected = [expected for painted, current, expected in rows]
assert actual == expected, (actual, expected)
print(json.dumps({"actual": actual, "expected": expected}))

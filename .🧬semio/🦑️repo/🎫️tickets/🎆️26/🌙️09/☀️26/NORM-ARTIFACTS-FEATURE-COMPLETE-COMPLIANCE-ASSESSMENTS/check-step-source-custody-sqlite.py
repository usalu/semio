"""🧺 Check neutral same-source and paid-transfer custody vectors with SQLite."""
import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️step-custody/🧪️tests/🔣️.json"
fixture_data = json.loads(fixture.read_text())
rows = fixture_data["transferCases"]
assert fixture_data["cases"] == ["complete", "cancel", "cancel-before-custody"]
assert fixture_data["loanOrder"] == "before-download-transfer"
db = sqlite3.connect(":memory:")
for row in rows:
    admitted = db.execute("select ? and ?", (row["sameSource"], row["copyGranted"])).fetchone()[0]
    assert bool(admitted) == row["transfer"]
    print(row["sameSource"], row["copyGranted"], bool(admitted))

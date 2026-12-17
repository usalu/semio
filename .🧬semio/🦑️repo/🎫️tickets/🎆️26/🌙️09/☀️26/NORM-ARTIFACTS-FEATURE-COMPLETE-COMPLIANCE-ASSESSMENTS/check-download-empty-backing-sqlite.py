"""🧹 Check the neutral original ephemeral backing receipt in SQLite."""
import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🧪️tests/🔣️.json"
row = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
actual = db.execute("select ? * ?, ? = 0", (row["capacity"], row["elementBytes"], 0)).fetchone()
assert actual == (row["releasedBytes"], 1)
assert (row["denied"], row["paid"]) == ("preserve", "retire-once")
print("release", actual[0], row["denied"], row["paid"])

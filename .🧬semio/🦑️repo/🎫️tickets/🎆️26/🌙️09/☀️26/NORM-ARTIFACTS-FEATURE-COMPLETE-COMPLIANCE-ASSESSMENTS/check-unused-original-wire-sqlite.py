"""🧾 Check the neutral original-wire retirement sequence with SQLite."""
import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧵️retained-command-job/🧪️tests/🔣️unused-original-wire.json"
row = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
result = db.execute("select json_extract(?, '$.input'), json_extract(?, '$.denied'), json_extract(?, '$.paid')", (json.dumps(row),) * 3).fetchone()
assert result == ("x", "preserve", "retire-once")
print(*result)

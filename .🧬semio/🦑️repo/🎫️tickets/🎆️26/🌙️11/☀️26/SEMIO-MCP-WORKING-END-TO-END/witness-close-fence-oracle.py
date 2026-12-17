import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/📃️mounted/🧪️tests/witness-close-fence.json"
db = sqlite3.connect(":memory:")
rows = json.loads(fixture.read_text())
for row in rows:
    parked = db.execute("select ? or ?", (row["requested"], row["receipt"])).fetchone()[0]
    assert bool(parked) == row["parked"], row
print(f"SQLite witness close fence: {len(rows)} cases passed")

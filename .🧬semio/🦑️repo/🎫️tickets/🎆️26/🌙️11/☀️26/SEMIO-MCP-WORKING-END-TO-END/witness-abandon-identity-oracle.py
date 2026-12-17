import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/📃️mounted/🧪️tests/witness-abandon-identity.json"
rows = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
for row in rows:
    accepted = db.execute("select ?=7 and ?=42 and ?=9", (row["receiver"], row["operation"], row["generation"])).fetchone()[0]
    assert bool(accepted) == row["matches"], row
print(f"SQLite witness abandonment identity: {len(rows)} cases passed")

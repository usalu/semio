import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🧫️fixtures/composed-hosted-identity.json"
db = sqlite3.connect(":memory:")
rows = json.loads(fixture.read_text())
for row in rows:
    conflict = db.execute("SELECT ? OR (? AND ?)", (row["canonicalClaim"], row["sameKind"], row["aliasClaim"])).fetchone()[0]
    assert bool(conflict) == row["conflict"], row
print(f"SQLite hosted identity oracle: {len(rows)} cases passed")

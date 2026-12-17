import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🖥️ui/📋️job-registry/cancellation-cases.json"
db = sqlite3.connect(":memory:")
rows = json.loads(fixture.read_text())
for row in rows:
    before, after = db.execute("select case when ? then 'RUNNING' else 'PENDING' end, case when ? or ? then case when ? then 'RUNNING' else 'PENDING' end else 'CANCELLED' end", (row["progress"],row["owned"],row["progress"],row["progress"])).fetchone()
    assert (before,after) == (row["before"],row["after"]), row
    assert not row["offer"] and row["finish"] == "CANCELLED"
print(f"SQLite job cancel arbitration: {len(rows)} cases passed")

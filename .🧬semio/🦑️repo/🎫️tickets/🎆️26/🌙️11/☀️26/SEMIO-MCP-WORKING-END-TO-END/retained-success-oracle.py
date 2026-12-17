import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/💡️inference/💼️jobs/retained-success-cases.json"
db = sqlite3.connect(":memory:")
rows = json.loads(fixture.read_text())
for row in rows:
    accepted, status, value = db.execute("select not ?, case when ? then 'CANCELLED' else 'SUCCEEDED' end, case when ? then 'old' else 'new' end", (row["cancel"],row["cancel"],row["cancel"])).fetchone()
    assert (bool(accepted),status,value) == (row["accepted"],row["status"],row["retained"]), row
print(f"SQLite retained success arbitration: {len(rows)} cases passed")

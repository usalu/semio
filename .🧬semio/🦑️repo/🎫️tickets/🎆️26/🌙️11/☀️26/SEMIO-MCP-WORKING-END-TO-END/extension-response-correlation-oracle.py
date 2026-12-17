import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🧪️tests/🧫️fixtures/extension-response-correlation.json"
rows = json.loads(fixture.read_text())
db = sqlite3.connect(":memory:")
db.execute("create table responses(request integer, kind text)")
for row in rows:
    db.execute("delete from responses")
    db.executemany("insert into responses values (?,?)", [(x["request"],x["kind"]) for x in row["responses"]])
    count, kind = db.execute("select count(*),min(kind) from responses where request=?", (row["request"],)).fetchone()
    result = "unanswered" if count == 0 else "failed" if count > 1 else kind
    assert result == row["expected"], row
print(f"SQLite extension response correlation: {len(rows)} cases passed")

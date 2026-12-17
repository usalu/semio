import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
base = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router"
table = json.loads((base / "🧬️schema/headless-evaluation.json").read_text())
fixture = json.loads((base / "🧪️tests/🧫️fixtures/🔣️.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table windows(app text primary key)")
db.executemany("insert into windows values (?)", [(x,) for x in table["kicks"][0]["mountedWindowAppIds"]])
for row in fixture["contextCases"]:
    found = db.execute("select exists(select 1 from windows where app=?)", (row["appId"],)).fetchone()[0]
    assert bool(found) == row["blocked"], row
print(f"SQLite mounted-window prerequisite: {len(fixture['contextCases'])} cases passed")

import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔀️dispatch/🧪️tests/🧫️fixtures/invoke-revision-cancellation.json"
db = sqlite3.connect(":memory:")
row = db.execute("select json_extract(?, '$.capability'), json_extract(?, '$.cancelledCode')", (fixture.read_text(), fixture.read_text())).fetchone()
assert row == ("test.editor.cmd.inspect", "CANCELLED")
print("SQLite invoke revision cancellation fixture passed")

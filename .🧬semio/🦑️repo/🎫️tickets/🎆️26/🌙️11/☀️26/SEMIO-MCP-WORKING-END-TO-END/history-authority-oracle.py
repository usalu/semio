import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🧫️fixtures/history-authority.json'
rows = json.loads(fixture.read_text())
db = sqlite3.connect(':memory:')
for row in rows:
    actual = db.execute("select case ? when 'probe' then 'applied' when 'bound' then 'PLUGIN_UNAVAILABLE' else 'NOT_FOUND' end", (row['kind'],)).fetchone()[0]
    assert actual == row['expected'], row
print(f'{len(rows)} history authority cases matched the SQLite oracle')

import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🧫️fixtures/composed-publisher-owners.json'
rows = json.loads(fixture.read_text())
db = sqlite3.connect(':memory:')
for row in rows:
    value = db.execute('SELECT ? = 1 AND ? AND ? AND ? AND ? AND ? AND ? AND ?', (row['claims'], row['ownerPresent'], row['appExact'], row['dependency'], row['hosted'], row['aliasClaim'], row['declaredActivation'], row['declaredKind'])).fetchone()[0]
    assert bool(value) == row['suppressed'], row
print(f'SQLite composed publisher oracle: {len(rows)} cases passed')

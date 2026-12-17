import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🧫️fixtures/dialect-owners.json'
data = json.loads(fixture.read_text())
db = sqlite3.connect(':memory:')
db.execute('CREATE TABLE owners (schema TEXT, kind TEXT, dialect TEXT, plugin TEXT, app TEXT)')
db.executemany('INSERT INTO owners VALUES (:schema,:kind,:dialect,:plugin,:app)', data['owners'])
for row in data['requests']:
    found = db.execute('SELECT DISTINCT plugin, app FROM owners WHERE schema=? OR kind=? OR dialect=? OR app=?', (row['query'],)*4).fetchall()
    assert ('ambiguous' if len(found)>1 else found[0][1] if found else None) == row.get('error', row.get('owner')), row
for row in data['histories']:
    found = db.execute('SELECT DISTINCT plugin, app FROM owners WHERE schema=? AND (? IS NULL OR dialect=?)', (row['schema'],row['dialect'],row['dialect'])).fetchall()
    assert ('ambiguous' if len(found)>1 else found[0][1] if found else 'missing') == row.get('error', row.get('owner')), row
print(f'SQLite dialect owner oracle: {len(data["requests"])} requests, {len(data["histories"])} histories')

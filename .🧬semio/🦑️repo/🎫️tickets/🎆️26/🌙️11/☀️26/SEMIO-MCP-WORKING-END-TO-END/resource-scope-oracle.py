import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧭️protocol/🧪️tests/🔬️long/🧫️resource-request-scope.json'
rows = json.loads(fixture.read_text())
db = sqlite3.connect(':memory:')
db.execute('create table active (request_id integer primary key, canceled integer not null)')
for row in rows:
    db.execute('insert into active values (?, 0)', (row['id'],))
    db.execute('update active set canceled = 1 where request_id = ?', (row['id'],))
    during = db.execute('select exists(select 1 from active where request_id = ? and canceled = 1)', (row['id'],)).fetchone()[0]
    db.execute('delete from active where request_id = ?', (row['id'],))
    after = db.execute('select exists(select 1 from active where request_id = ? and canceled = 1)', (row['id'],)).fetchone()[0]
    assert (bool(during), bool(after)) == (row['during'], row['after']), row['mode']
print(f'{len(rows)} request scope cases matched the SQLite oracle')

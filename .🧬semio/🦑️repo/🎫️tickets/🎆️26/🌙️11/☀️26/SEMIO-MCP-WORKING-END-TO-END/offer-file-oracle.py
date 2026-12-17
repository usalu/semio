import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[7]
fixture = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🛰️agent-bridge-rendezvous/🧪️tests/🔐️offer-file.json'
rows = json.loads(fixture.read_text())
db = sqlite3.connect(':memory:')
db.execute('create table cases (kind text, regular integer, private integer, same_name integer, bytes integer, links integer)')
db.executemany('insert into cases values (?,?,?,?,?,?)', [
    ('regular', 1, 1, 1, 512, 1), ('wrong-name', 1, 1, 0, 512, 1),
    ('oversized', 1, 1, 1, 16385, 1), ('symlink', 0, 1, 1, 512, 1), ('hardlink', 1, 1, 1, 512, 2), ('public', 1, 0, 1, 512, 1),
])
for row in rows:
    actual = db.execute('select regular and private and same_name and bytes <= 16384 and links = 1 from cases where kind = ?', (row['kind'],)).fetchone()
    assert actual is not None and bool(actual[0]) == row['accept'], row['name']
print(f'{len(rows)} offer-file cases matched the independent SQLite oracle')

import base64
import json
import sqlite3
from pathlib import Path

root = Path.cwd()
fixture = root / '✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🧪️tests/🧫️fixtures/🎞️parts.json'
cases = json.loads(fixture.read_text())['outOfOrder']
total, width, limit = 262144, 14, 65536
max_cells = limit * 6 // width
count = (total + max_cells - 1) // max_cells
run = (total + count - 1) // count
parts = (total + run - 1) // run
db = sqlite3.connect(':memory:')
db.execute('CREATE TABLE staged (part INTEGER PRIMARY KEY, source INTEGER NOT NULL, revision INTEGER NOT NULL, payload TEXT NOT NULL)')
active = b'old'
for row in cases:
    at, kind = row['part'], row.get('kind')
    first = at * run + (kind == 'geometry')
    length = min(run, total - at * run)
    source = 7
    revision = 42 if kind in ('metadata', 'run') else 0
    claimed_parts = 2**32-1 if kind == 'huge' else parts
    data = base64.b64encode(bytes((length * width + 7) // 8)).decode()
    if kind == 'malformed': data = '!' + data[1:]
    if kind == 'conflict': data = 'B' + data[1:]
    phase = 'ignored'
    try:
        base64.b64decode(data, validate=True)
        valid = claimed_parts == parts and first == at * run and len(data) <= (length * width + 7) // 8 * 4 // 3 + 4
    except ValueError:
        valid = False
    previous = db.execute('SELECT source,revision FROM staged LIMIT 1').fetchone()
    same = previous is None or previous == (source, revision)
    if valid and not same and at == 0:
        db.execute('DELETE FROM staged')
        same = True
    if valid and same and db.execute('SELECT 1 FROM staged WHERE part=?', (at,)).fetchone() is None:
        db.execute('INSERT INTO staged VALUES (?, ?, ?, ?)', (at, source, revision, data))
        phase = 'staged'
        if db.execute('SELECT count(*) FROM staged').fetchone()[0] == parts:
            assert [v[0] for v in db.execute('SELECT part FROM staged ORDER BY part')] == list(range(parts))
            active = b'new'
            db.execute('DELETE FROM staged')
            phase = 'ready'
    assert phase == row['phase'], row
    if phase != 'ready': assert active == b'old'
assert active == b'new'
print(f'SQLite/base64 oracle passed {len(cases)} delivery steps')

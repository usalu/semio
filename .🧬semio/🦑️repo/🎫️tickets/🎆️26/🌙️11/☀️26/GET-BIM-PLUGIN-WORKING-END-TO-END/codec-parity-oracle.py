import json
import sqlite3
from pathlib import Path

vectors = json.loads(Path(__file__).with_name('codec-parity-vectors.json').read_text())
db = sqlite3.connect(':memory:')
for case in vectors:
    actual = db.execute('select not exists (select 1 from json_each(?) where key not in (select value from json_each(?)))', (json.dumps(case['object']), json.dumps(case['fields']))).fetchone()[0]
    assert bool(actual) == case['allowed'], case['type']
print(f'{len(vectors)} outer-key policy vectors match SQLite JSON oracle')

"""📇 Verify physical Type 5 SQLite tables with Python's independent SQLite engine."""
from pathlib import Path
import json
import sqlite3

root = Path(__file__).resolve().parents[7]
base = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot'
cases = json.loads((base / '🧪️tests/🧫️fixtures/type5.json').read_text(encoding='utf-8'))
with sqlite3.connect(':memory:') as db:
    db.executescript((base / '🗄️.sql').read_text(encoding='utf-8'))
    for index, name in enumerate(('product', 'variant'), 1):
        value = cases[name]
        recognition = value['recognition']
        table = 'iso16757_' + name + '_type5'
        db.execute(f'insert into {table} values (?,?,?,?,?,?,?,?,?)', (index, index, 0, value['geometryId'], recognition['result'], recognition['assessedClassId'], recognition['assessedGeometryFingerprint'], recognition['assessor'], recognition['assessedAt']))
        assert db.execute(f'select geometry_id,result,assessor from {table}').fetchone() == (value['geometryId'], recognition['result'], recognition['assessor'])
        for result, assessor in [('unknown', 'reviewer'), ('recognized', None)]:
            try:
                db.execute(f'insert into {table} values (?,?,?,?,?,?,?,?,?)', (index+10, index, 0, 'g', result, 'c', 'f', assessor, 't'))
            except sqlite3.IntegrityError:
                pass
            else:
                raise AssertionError('invalid recognition accepted')
    assert db.execute('pragma integrity_check').fetchone()[0] == 'ok'
print('SQLite preserved both recognition results and refused incomplete or unknown assessments')

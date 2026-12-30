import json, sqlite3
from pathlib import Path

cases = json.loads(Path(__file__).with_name('lane-focus-vectors.json').read_text())['cases']
db = sqlite3.connect(':memory:')
db.execute('create table attempt (prior text, requested text, spawned integer, units integer, success integer)')
for c in cases:
    db.execute('delete from attempt')
    db.execute('insert into attempt values (?, ?, ?, ?, ?)', (c['previous'], c['requested'], c['child'], c['units'], c['success']))
    actual = db.execute('select case when spawned and (units > 0 or success) then requested else prior end from attempt').fetchone()[0]
    assert actual == c['expected'], (c['name'], actual, c['expected'])
print(f'PASS {len(cases)} neutral lane-focus vectors (SQLite oracle)')

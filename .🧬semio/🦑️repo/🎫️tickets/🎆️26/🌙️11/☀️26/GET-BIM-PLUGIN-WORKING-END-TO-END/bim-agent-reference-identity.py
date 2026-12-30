from pathlib import Path
import json
import sqlite3

vectors = json.loads(Path(__file__).with_name('bim-agent-reference-identity.vectors.json').read_text())
db = sqlite3.connect(':memory:')
db.execute('create table live(authority text, window_id text, kind text, generation integer, revision text)')
for row in vectors:
    db.execute('delete from live')
    if row['live'] is not None:
        live = row['live']
        db.execute('insert into live values(?,?,?,?,?)', tuple(live[k] for k in ('authority','windowId','kind','generation','revision')))
    captured = row['captured']
    values = tuple(captured[k] for k in ('authority','windowId','kind','generation','revision'))
    actual = bool(db.execute('select exists(select 1 from live where authority=? and window_id=? and kind=? and generation=? and revision=?)', values).fetchone()[0])
    assert actual == row['current'], row['name']
    assert (row['live'] == captured) == actual, row['name']
print(f'checked {len(vectors)} identity cases against SQLite')

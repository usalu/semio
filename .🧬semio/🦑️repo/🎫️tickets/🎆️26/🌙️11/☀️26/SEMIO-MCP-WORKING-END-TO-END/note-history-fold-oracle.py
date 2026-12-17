import json, sqlite3
from pathlib import Path
rows = json.loads(Path(__file__).with_name('note-history-fold-cases.json').read_text())
db = sqlite3.connect(':memory:')
db.execute('create table sequence(position integer primary key, id text not null, active integer not null)')
for row in rows:
    op = row['operation']
    if op == 'commit':
        db.execute('delete from sequence where active=0')
        db.execute('insert into sequence values ((select coalesce(max(position),0)+1 from sequence),?,1)',(row['id'],))
    elif op == 'undo':
        db.execute('update sequence set active=0 where position=(select max(position) from sequence where active=1)')
    elif op == 'redo':
        db.execute('update sequence set active=1 where position=(select min(position) from sequence where active=0)')
    else:
        assert op in ('baseline','restart')
    actual = [value for value, in db.execute('select id from sequence where active=1 order by position')]
    assert actual == row['expected'], row
print(f'SQLite: {len(rows)} expected undo/redo/branch cases passed')

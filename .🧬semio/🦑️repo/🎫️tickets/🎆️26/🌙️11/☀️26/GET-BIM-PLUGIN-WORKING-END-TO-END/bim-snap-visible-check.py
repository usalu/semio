import json, pathlib, sqlite3
rows=json.loads(pathlib.Path(__file__).with_name('bim-snap-visible-vectors.json').read_text())
db=sqlite3.connect(':memory:')
db.execute('create table hidden(id text primary key)')
for row in rows:
    db.execute('delete from hidden')
    db.executemany('insert into hidden values (?)',[(v,) for v in row['hidden']])
    visible=all(owner is None or db.execute('select not exists(select 1 from hidden where id=?)',(owner,)).fetchone()[0] for owner in row['owners'])
    assert bool(visible) is row['admitted']
print('SQLite owner and sentinel oracle passed')

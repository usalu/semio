import json, sqlite3
from pathlib import Path
cases = json.loads(Path(__file__).with_name('core-cache-concurrent.cases.json').read_text())
db = sqlite3.connect(':memory:')
db.executescript('create table writes(label text primary key); create table deletions(label text);')
for case in cases:
    db.execute('delete from writes'); db.execute('delete from deletions')
    db.executemany('insert into writes values(?)', [(x,) for x in case['writes']])
    db.executemany('insert into deletions values(?)', [(x,) for batch in case['deletions'] for x in batch])
    remaining = [row[0] for row in db.execute('select label from writes where not exists(select 1 from deletions where deletions.label=writes.label) order by label')]
    assert remaining == sorted(case['retained']), (case['name'], remaining)
print(len(cases), 'independent SQLite deletion-order vectors passed')

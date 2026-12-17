"""📐 Cross-check layout publication serial cases with SQLite."""
from pathlib import Path
import json,sqlite3
p=Path(__file__).parent
cases=json.loads((p/'canvas-layout-publication-cases-dec13.json').read_text())
with sqlite3.connect(':memory:') as db:
    db.execute('create table events (position integer primary key, generation integer not null)')
    db.executemany('insert into events values (?,?)',enumerate(cases['generations'],1))
    actual=[row[0] for row in db.execute('select sum(case when generation <> 0 then 1 else 0 end) over (order by position) from events order by position')]
assert actual==cases['epochs']
print('SQLite',sqlite3.sqlite_version,'accepted epoch sequence',actual)

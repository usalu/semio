"""👀 Independently select the opening actor using SQLite."""
import json,sqlite3
from pathlib import Path
vectors=json.loads(Path(__file__).with_name('opening-owner-vectors.json').read_text())
db=sqlite3.connect(':memory:');db.execute('create table turns (position integer, actor text, progress integer)')
for case in vectors:
 db.execute('delete from turns');db.executemany('insert into turns values (?,?,?)',[(i,*row) for i,row in enumerate(case['turns'])])
 got=[r[0] for r in db.execute('select progress from turns where actor = ? order by position',(case['actor'],))]
 assert got==case['expected']
print('five actor ownership vectors passed SQLite')

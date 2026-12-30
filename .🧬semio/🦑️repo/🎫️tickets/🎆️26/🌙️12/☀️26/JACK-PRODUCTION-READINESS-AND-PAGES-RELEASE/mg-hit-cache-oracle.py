import json, sqlite3
from pathlib import Path
c=sqlite3.connect(':memory:')
for row in json.loads((Path(__file__).parent/'mg-hit-cache-cases.json').read_text()):
 p=row['positions']; c.execute('create table if not exists q(i integer, x real)');c.execute('delete from q');c.executemany('insert into q values (?,?)',enumerate(p)); r=c.execute('select a.i from q a join q b on b.i=a.i+1 where ? < (a.x+b.x)/2 order by a.i limit 1',(row['x'],)).fetchone(); assert (r[0] if r else len(p)-1)==row['expected'],row
print('sqlite oracle passed')

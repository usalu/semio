from pathlib import Path
import sqlite3,json
f=json.loads((Path(__file__).parent/'ifc-bcf-storey-row-vectors.json').read_text())
db=sqlite3.connect(':memory:');db.execute('create table rows(id text,building text,level integer)');db.executemany('insert into rows values(:id,:building,:level)',f['rows'])
for r in f['rows']:
 if r['level']>=0:
  q="select id from rows where building=:building and level>=0 and (level<:level or (level=:level and id<:id)) order by level desc,id desc limit 1"
 else:
  q="select id from rows where building=:building and level<0 and (level>:level or (level=:level and id>:id)) order by level asc,id asc limit 1"
 v=db.execute(q,r).fetchone();assert (v[0] if v else None)==r['parent'],r
print(len(f['rows']),'authored predecessor fixture rows agree with SQLite')

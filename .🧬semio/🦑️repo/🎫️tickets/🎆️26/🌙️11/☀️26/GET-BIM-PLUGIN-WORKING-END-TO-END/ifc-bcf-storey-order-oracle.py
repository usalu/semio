from pathlib import Path
from functools import cmp_to_key
import sqlite3,json
f=json.loads((Path(__file__).parent/'ifc-bcf-storey-order-vectors.json').read_text())
def cmp(a,b):
 def bytecmp(x,y):
  x=x.encode();y=y.encode()
  for i in range(max(len(x),len(y))+1):
   if i>=len(x) or i>=len(y):return (i<len(x))-(i<len(y))
   if x[i]!=y[i]:return (x[i]>y[i])-(x[i]<y[i])
 x=bytecmp(a['building'],b['building'])
 if x:return x
 x=(a['level']<0)-(b['level']<0)
 if x:return x
 x=(a['level']>b['level'])-(a['level']<b['level'])
 if x:return -x if a['level']<0 else x
 x=bytecmp(a['id'],b['id'])
 return -x if a['level']<0 else x
actual=[r['id'] for r in sorted(f['rows'],key=cmp_to_key(cmp))]
db=sqlite3.connect(':memory:');db.execute('create table rows(id text,building text,level integer)');db.executemany('insert into rows values(:id,:building,:level)',f['rows'])
oracle=[r[0] for r in db.execute('select id from rows order by building, level<0, case when level<0 then -level else level end, case when level>=0 then id end asc, case when level<0 then id end desc')]
assert actual==oracle==f['expected'],(actual,oracle)
print('7 storeys: stepped byte-order model agrees with SQLite')

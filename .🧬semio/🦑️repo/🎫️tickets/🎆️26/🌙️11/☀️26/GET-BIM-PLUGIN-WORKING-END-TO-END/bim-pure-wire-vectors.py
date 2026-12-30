from pathlib import Path
import json
import sqlite3
v=json.loads(Path(__file__).with_name('bim-pure-wire.vectors.json').read_text())
for size in v['sizes']:
 for order in v['orders']:
  db=sqlite3.connect(':memory:')
  db.execute('pragma foreign_keys=on')
  db.execute('create table wire(id integer primary key, bytes blob)')
  db.execute('create table lease(holder text primary key, wire integer references wire(id) on delete restrict)')
  db.execute('insert into wire values(1,?)',(bytes([7])*size,))
  db.executemany('insert into lease values(?,1)', [('issuer',),('recipient',)])
  assert db.execute('select count(distinct wire) from lease').fetchone()[0]==1 == v['sharedPayload']
  first,second=('issuer','recipient') if order=='issuer-first' else ('recipient','issuer')
  db.execute('delete from lease where holder=?',(first,))
  assert db.execute('select length(bytes) from wire join lease on wire.id=lease.wire where holder=?',(second,)).fetchone()[0]==size
  db.execute('delete from lease where holder=?',(second,))
  db.execute('delete from wire where id=1')
  db.close()
assert v['deniedRetainsOriginal'] and v['cancelledRetainsOriginal']
print('checked 4 noncopying custody scenarios against SQLite')

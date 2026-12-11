import json,sqlite3
from pathlib import Path
rows=json.loads(Path(__file__).with_name('store-original-mailbox-fence-cases.json').read_text(encoding='utf-8'));db=sqlite3.connect(':memory:');db.execute('CREATE TABLE route(active INTEGER,closing INTEGER,pending INTEGER)')
def update(sql):db.execute(sql)
def state():return db.execute('SELECT active,closing,pending FROM route').fetchone()
for row in rows:
 db.execute('DELETE FROM route');db.execute('INSERT INTO route VALUES(1,0,0)');name=row['name']
 if name in ('dropped-fence','explicit-cancel'):
  update('UPDATE route SET closing=1,pending=1 WHERE active=1 AND closing=0');update('UPDATE route SET pending=0');assert state()==(1,1,0)
  if name=='explicit-cancel':update('UPDATE route SET pending=1 WHERE active=1 AND closing=0');assert state()==(1,1,0)
  update('UPDATE route SET active=0,closing=0')
 elif name=='wake-reentrant':
  update('UPDATE route SET closing=1,pending=1 WHERE active=1');update('UPDATE route SET active=0,closing=0');assert state()==(0,0,1);update('UPDATE route SET pending=0')
 elif name=='response-full':
  update('UPDATE route SET closing=1 WHERE active=1');assert state()==(1,1,0);update('UPDATE route SET active=0,closing=0')
 else:update('UPDATE route SET active=0,closing=0');update('UPDATE route SET pending=1 WHERE active=1 AND closing=0')
 assert state()==(0,0,0),name
print('SQLite mailbox fence oracle:',len(rows),'cases passed')

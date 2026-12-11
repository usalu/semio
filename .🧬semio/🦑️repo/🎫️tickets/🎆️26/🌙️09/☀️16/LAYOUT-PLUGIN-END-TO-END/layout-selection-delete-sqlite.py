import json,sqlite3
from pathlib import Path
f=json.loads(Path(__file__).with_name('layout-selection-delete-cases.json').read_text(encoding='utf-8'));db=sqlite3.connect(':memory:');db.executescript('CREATE TABLE layer(id TEXT,rank INTEGER,visible INTEGER);CREATE TABLE frame(id TEXT,layer TEXT,x REAL,y REAL,w REAL,h REAL,visible INTEGER,blocked INTEGER,rank INTEGER);')
for i,r in enumerate(f['layers']):db.execute('INSERT INTO layer VALUES(?,?,?)',(r['id'],i,r['visible']))
for i,r in enumerate(f['frames']):db.execute('INSERT INTO frame VALUES(?,?,?,?,?,?,?,?,?)',(r['id'],r['layer'],*r['bounds'][:4],r['visible'],r['blocked'],i))
for row in f['selection']:
 hit=db.execute('SELECT f.id FROM frame f JOIN layer l ON l.id=f.layer WHERE f.visible AND l.visible AND ? BETWEEN f.x AND f.x+f.w AND ? BETWEEN f.y AND f.y+f.h ORDER BY l.rank DESC,f.rank DESC LIMIT 1',row['point']).fetchone()
 answer='none' if row['button']!=0 or row['surface']!='blueprint' else ('clear' if hit is None else ('invertive:' if row['extend'] else 'replace:')+hit[0])
 assert answer==row['expect'],(row['name'],answer)
actual=[r[0] for r in db.execute('SELECT s.value FROM json_each(?) s JOIN frame f ON f.id=s.value WHERE NOT f.blocked ORDER BY s.key',(json.dumps(f['deletion']['selected']),))]
assert actual==f['deletion']['expected'],actual
print('SQLite selection/delete oracle:',len(f['selection']),'selection cases and one deletion case passed')

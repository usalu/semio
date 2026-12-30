from pathlib import Path
import json,sqlite3
v=json.loads(Path(__file__).with_name('bim-pure-wire-ingress.vectors.json').read_text())
db=sqlite3.connect(':memory:')
db.execute('create table source(payload text, decoder integer)')
db.execute('insert into source values(?,?)',('p1',17))
for row in v:
 if row['cancel']: actual='cancel'
 elif not row['grant']: actual='pending'
 elif row['phase']=='admit': actual='admitted'
 elif row['phase']=='bind':
  same=db.execute('select exists(select 1 from source where payload=?)',(row['payload'],)).fetchone()[0]
  actual='refuse' if not same else ('pending' if row['decoder'] is None else 'bound')
 else:
  same=db.execute('select exists(select 1 from source where payload=? and decoder=?)',(row['payload'],row['decoder'])).fetchone()[0]
  actual='bound' if same else 'refuse'
 assert actual==row['expected'],row['name']
print(f'checked {len(v)} split-recipient ingress model cases against SQLite')

from pathlib import Path
import sqlite3,json
f=json.loads((Path(__file__).parent/'ifc-bcf-storey-name-vectors.json').read_text())
db=sqlite3.connect(':memory:')
for c in f['cases']:
 actual=db.execute("select 'storey:' || ?",(c['id'],)).fetchone()[0]
 assert actual==c['name']
assert f['actions']==['reserve-denied','append','cancel','foreign-close','owner-close']
print(len(f['cases']),'SQLite name fixture cases pass')

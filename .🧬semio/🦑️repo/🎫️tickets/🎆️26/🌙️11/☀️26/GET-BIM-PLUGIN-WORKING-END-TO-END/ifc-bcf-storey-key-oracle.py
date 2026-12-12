from pathlib import Path
import sqlite3,json
f=json.loads((Path(__file__).parent/'ifc-bcf-storey-key-vectors.json').read_text())
db=sqlite3.connect(':memory:')
for row in f['rows']:
 kind,key,name=db.execute("select 'Storey', ?, 'storey:' || ?",(row['id'],row['id'])).fetchone()
 assert (kind,key,name)==(row['kind'],row['id'],row['name'])
print(len(f['rows']),'typed key and name vectors agree with SQLite')

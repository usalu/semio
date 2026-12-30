import json, sqlite3
from pathlib import Path
rows=json.loads(Path(__file__).with_name('retained-pair-key.json').read_text())
db=sqlite3.connect(':memory:')
for row in rows:
 data=row['a'].encode(); expected=len(data).to_bytes(8,'big')+data+row['b'].encode()
 assert db.execute('select lower(hex(?))',(expected,)).fetchone()[0]==row['hex']
assert rows[1]['hex']!=rows[2]['hex']
print(len(rows),'pair-key vectors passed')

import json
from pathlib import Path
import sqlite3

p=Path(__file__).with_name('actor-failure-take.json')
rows=json.loads(p.read_text())
db=sqlite3.connect(':memory:')
for row in rows:
    actual=db.execute('select ? and ? and ? and ? and ?',tuple(row[k] for k in ('source','permit','home','funded','present'))).fetchone()[0]
    assert bool(actual)==row['transfer'],row
print(f'{len(rows)} accepted-transfer cases matched SQLite {sqlite3.sqlite_version}')

import json,sqlite3
from pathlib import Path
rows=json.loads(Path(__file__).with_name('products-state-disjoint-authority-dec13.json').read_text())
db=sqlite3.connect(':memory:')
query='select :exactProduct and :exactState and :unknown = 0 and :product + :state <= :capacity'
for row in rows:
 assert bool(db.execute(query,row).fetchone()[0]) == row['expected'],row['name']
print(f'{len(rows)} independent SQLite disjoint-budget cases passed')

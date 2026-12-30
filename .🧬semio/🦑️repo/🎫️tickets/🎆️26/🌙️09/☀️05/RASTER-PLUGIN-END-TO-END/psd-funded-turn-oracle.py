import json, sqlite3
from pathlib import Path
D=Path(__file__).parent
rows=json.loads((D/'psd-funded-turn-vectors.json').read_text())['cases']
db=sqlite3.connect(':memory:')
for row in rows:
    demand,grant=row['demand'],row['grant']
    params=[int(row['cancelled']),demand['items'],demand['depth']]+[x for key in ('items','copy','capacity','release','depth') for x in (demand[key],grant[key])]
    actual=db.execute('SELECT ?=0 AND ?>0 AND ?>0 AND ?<=? AND ?<=? AND ?<=? AND ?<=? AND ?<=?',params).fetchone()[0]
    assert bool(actual)==row['eligible'],row['name']
print('SQLite admission eligibility oracle:',len(rows),'vectors; no allocation or progress claimed')

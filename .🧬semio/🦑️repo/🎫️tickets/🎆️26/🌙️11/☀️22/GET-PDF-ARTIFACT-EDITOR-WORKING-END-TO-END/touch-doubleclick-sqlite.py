import json,sqlite3
from pathlib import Path
v=json.loads(Path(__file__).with_name('touch-doubleclick-vectors.json').read_text());db=sqlite3.connect(':memory:')
for row in v:
 x,y=db.execute('select 100.0 + (? - 400.0/2)/1.0, 80.0 + (? - 300.0/2)/1.0',row['screen']).fetchone();assert [x,y]==row['expected'];assert (2 if row['kind']=='touch' else 1)==row['zoom']
print('SQLite checked pre-fit world points and fit cases:',len(v))

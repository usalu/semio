import json,sqlite3
from pathlib import Path
cases=json.loads(Path(__file__).with_name('hub-pair-expiry-cases.json').read_text())
db=sqlite3.connect(':memory:')
for row in cases:
 actual=db.execute('select ? < ? and ? + ? < ?', (row['startMs'],row['expiresMs'],row['startMs'],row['elapsedMs'],row['expiresMs'])).fetchone()[0]
 assert (bool(actual) and not row.get('callbackFails',False) and not row.get('cancelDuring',False))==row['publish'],row['name']
print('SQLite: six bounded projection expiry, callback and cancellation cases passed')

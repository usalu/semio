import json,sqlite3
from pathlib import Path
rows=json.loads(Path(__file__).with_name('hub-original-page-settlement-cases.json').read_text(encoding='utf-8'));db=sqlite3.connect(':memory:')
for row in rows:
 result,close_calls=db.execute("SELECT CASE WHEN :closeFails THEN 'close' WHEN :missing THEN 'missing' ELSE 'ok' END,1",row).fetchone();assert (result,close_calls)==(row['expected'],row['closeCalls']),row['name']
print('SQLite page-settlement oracle:',len(rows),'cases passed')

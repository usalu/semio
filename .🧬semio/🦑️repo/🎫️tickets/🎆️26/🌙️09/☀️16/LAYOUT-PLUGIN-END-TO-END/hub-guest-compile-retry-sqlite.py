import json,sqlite3
from pathlib import Path
rows=json.loads(Path(__file__).with_name('hub-guest-compile-retry-cases.json').read_text(encoding='utf-8'));db=sqlite3.connect(':memory:')
query="""SELECT CASE :first WHEN 'Cancelled' THEN 'cancelled' WHEN 'Stalled' THEN 'stalled' WHEN 'DeadlineExceeded' THEN 'deadline' WHEN 'Catalog' THEN 'catalog' WHEN 'Other' THEN 'other-catalog' ELSE 'ok' END,CASE WHEN :first IN ('Cancelled','Stalled','DeadlineExceeded') THEN 'Staged' WHEN :first='Ok' THEN 'Ready' ELSE 'Refused' END,CASE WHEN :first IN ('Cancelled','Stalled','DeadlineExceeded','Ok') THEN 'ok' WHEN :first='Catalog' THEN 'catalog' ELSE 'other-catalog' END,CASE WHEN :first IN ('Cancelled','Stalled','DeadlineExceeded') THEN 2 ELSE 1 END"""
for row in rows:
 actual=db.execute(query,row).fetchone();expected=(row['expected'],row['phase'],row['retry'],row['compiles']);assert actual==expected,(row['first'],actual,expected)
print('SQLite compile retry oracle:',len(rows),'cases passed')

import json,sqlite3
from pathlib import Path
rows=json.loads(Path(__file__).with_name('hub-original-queued-cases.json').read_text(encoding='utf-8'));db=sqlite3.connect(':memory:')
query="""WITH events AS (SELECT CAST(key AS INTEGER) AS n,value FROM json_each(:frames)), state AS (SELECT e.*,EXISTS(SELECT 1 FROM events b WHERE b.value='bad-page' AND b.n<e.n) AS corrupt FROM events e) SELECT CASE WHEN value='error' THEN 'unavailable' WHEN corrupt AND value IN ('closed','missing') THEN 'corrupt' WHEN :cancelled AND value='missing' THEN 'closed' ELSE value END FROM state WHERE value!='bad-page' AND NOT ((:cancelled OR corrupt) AND value IN ('progress','opened','page')) ORDER BY n LIMIT 1"""
for row in rows:
 result=db.execute(query,{'cancelled':row['cancelled'],'frames':json.dumps(row['frames'])}).fetchone()[0];assert result==row['expected'],row['name']
print('SQLite queued-cancel oracle:',len(rows),'cases passed')

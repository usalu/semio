import json,sqlite3
from pathlib import Path
fixture=json.loads(Path(__file__).with_name('hub-query-capacity-cases.json').read_text(encoding='utf-8'))
con=sqlite3.connect(':memory:')
query='''WITH RECURSIVE ticks(n) AS (SELECT 0 UNION ALL SELECT n+1 FROM ticks WHERE n<128), events AS (SELECT n,CASE WHEN :failAt IS NOT NULL AND n>=:failAt THEN :failure WHEN :freeAt IS NOT NULL AND n>=:freeAt THEN 'permit' WHEN :parked=:capacity THEN 'capacity' ELSE NULL END AS result FROM ticks) SELECT n,result FROM events WHERE result IS NOT NULL ORDER BY n LIMIT 1'''
for case in fixture['cases']:
 row=con.execute(query,{**case,'capacity':fixture['capacity']}).fetchone()
 assert row==(case['sleeps'],case['result']),(case['name'],row)
 assert row[0]+1==case['checks'],case['name']
print('SQLite capacity oracle:',len(fixture['cases']),'cases passed')

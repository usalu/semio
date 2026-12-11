import json, sqlite3
from pathlib import Path
fixture=json.loads(Path('🌎️hub/🗿️artifact-authority/🧪️tests/🧫️fixtures/⏱️operation-wait/🔣️.json').read_text(encoding='utf-8'))
con=sqlite3.connect(':memory:')
query='''WITH steps AS (SELECT CAST(key AS INTEGER) AS n,json_extract(value,'$.now') AS now,json_extract(value,'$.action') AS action,json_extract(value,'$.result') AS expected FROM json_each(:steps)), prior AS (SELECT *,MAX(CASE WHEN action='checkpoint' AND expected='ok' THEN now END) OVER (ORDER BY n ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING) AS checkpoint FROM steps) SELECT n,expected,CASE WHEN action='cancel' THEN 'cancelled' WHEN :bound='deadline' AND now>=:value THEN 'deadline' WHEN :bound='stall' AND MAX(0,now-MAX(:start,COALESCE(checkpoint,:start)))>=:value THEN 'stalled' ELSE 'ok' END FROM prior ORDER BY n'''
count=0
for case in fixture['cases']:
 for index,expected,actual in con.execute(query,{'steps':json.dumps(case['steps']),'bound':case['bound'],'value':case['value'],'start':fixture['start']}):
  assert actual==expected,(case['name'],index,expected,actual)
  count+=1
print('SQLite wait-bound oracle:',len(fixture['cases']),'cases,',count,'steps passed')

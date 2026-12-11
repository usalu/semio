import json, sqlite3
from pathlib import Path
rows=json.loads(Path(__file__).with_name('hub-native-cleanup-cases.json').read_text(encoding='utf-8'))
con=sqlite3.connect(':memory:')
query='''WITH statuses AS (SELECT CAST(key AS INTEGER) AS n,value,lag(value) OVER (ORDER BY CAST(key AS INTEGER)) AS prior FROM json_each(:statuses)), facts AS (SELECT EXISTS(SELECT 1 FROM json_each(:retire) WHERE value='Err') AS refused,EXISTS(SELECT 1 FROM json_each(:retire) WHERE value='Some') AS retired,EXISTS(SELECT 1 FROM statuses WHERE value='Failed' AND prior='Failed') AS repeated,EXISTS(SELECT 1 FROM statuses WHERE value='Complete') AS complete, (SELECT count(*) FROM statuses WHERE value='Pending') AS pending), decision AS (SELECT *, CASE WHEN refused OR repeated OR NOT complete OR pending>=64 THEN 1 ELSE 0 END AS parked FROM facts) SELECT parked,CASE WHEN refused THEN 'retire-error' WHEN parked THEN 'parked' WHEN retired AND :outcome='error' THEN 'combined' WHEN retired THEN 'retired' ELSE :outcome END FROM decision'''
for row in rows:
 parked,result=con.execute(query,{'statuses':json.dumps(row['statuses']),'retire':json.dumps(row['retire']),'outcome':row['outcome']}).fetchone()
 assert parked==row['parked'] and result==row['expected'],(row['name'],parked,result)
print('independent SQLite oracle:',len(rows),'cases passed')

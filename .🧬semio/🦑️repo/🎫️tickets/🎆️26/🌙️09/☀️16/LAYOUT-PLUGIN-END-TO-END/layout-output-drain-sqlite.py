import json,sqlite3
from pathlib import Path
fixture=json.loads(Path(__file__).with_name('layout-output-drain-cases.json').read_text(encoding='utf-8'));db=sqlite3.connect(':memory:')
for row in fixture['cases']:
 chunks=[item[0] for item in db.execute('WITH RECURSIVE ranges(start) AS (SELECT 0 UNION ALL SELECT start+:width FROM ranges WHERE start+:width<:length) SELECT MIN(:width,:length-start) FROM ranges WHERE start<:length',{'width':fixture['chunkBytes'],'length':row['length']})]
 assert chunks==row['chunks'],(row['length'],chunks)
 assert sum(chunks)==row['length']
print('SQLite drain oracle:',len(fixture['cases']),'boundary cases passed')

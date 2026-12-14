import json
import pathlib
import sqlite3
p=pathlib.Path(__file__).parent
corpus=json.loads((p/'hub-singleton-cut-witness-cases-dec13.json').read_text())
db=sqlite3.connect(':memory:')
db.execute('CREATE TABLE case_data(id TEXT, expected_cut TEXT, expected TEXT, actual TEXT, accepted INTEGER)')
for row in corpus['cases']:
 db.execute('INSERT INTO case_data VALUES(?,?,?,?,?)',(row['id'],row['expectedCut'],json.dumps(row['expected'],sort_keys=True),json.dumps(row['witness'],sort_keys=True),row['accepted']))
result=db.execute("SELECT id FROM case_data WHERE accepted != (json_extract(actual,'$.sourceCutDigest')=expected_cut AND actual=expected)").fetchall()
assert not result, result
print('SQLite proposed singleton cut witness:',len(corpus['cases']),'cases passed')

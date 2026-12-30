import json,pathlib,sqlite3
p=pathlib.Path(__file__).parent
cases=json.loads((p/'close-replacement-lease-cases.json').read_text());db=sqlite3.connect(':memory:')
db.execute('create table cases(name text, key text, replacement text, admitted integer, expected integer)')
for c in cases:db.execute('insert into cases values(?,?,?,?,?)',(c['name'],c['key'],c['replace'],c['admit'],c['expectedOld']))
rows=db.execute('select name, expected, not (admitted=1 and key=replacement) from cases').fetchall()
assert all(want==got for _,want,got in rows),rows
print('Independent SQLite lease oracle: %d cases passed'%len(rows))

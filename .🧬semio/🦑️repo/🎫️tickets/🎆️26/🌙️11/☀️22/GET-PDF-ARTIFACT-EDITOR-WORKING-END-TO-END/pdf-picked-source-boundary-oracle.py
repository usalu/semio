import json, pathlib, sqlite3
f=json.loads(pathlib.Path(__file__).with_name('pdf-picked-source-boundary.json').read_text())
db=sqlite3.connect(':memory:')
db.execute('create table cases(name text, extent integer, owner integer, revision integer, operation integer, sealed integer, active integer, unspent integer, expected text)')
for c in f['cases']:
    db.execute('insert into cases values(?,?,?,?,?,?,?,?,?)',tuple(c[k] for k in ('name','extent','owner','revision','operation','sealed','active','unspent','expected')))
rows=db.execute("select name, expected, case when extent between 1 and ? and owner=1 and revision=1 and operation=1 and sealed=1 and active=1 and unspent=1 then 'admit' else 'refuse' end from cases",(f['maximum'],)).fetchall()
assert all(expected==actual for _,expected,actual in rows), rows
print(f'Independent SQLite picked-source boundary: {len(rows)} cases passed')

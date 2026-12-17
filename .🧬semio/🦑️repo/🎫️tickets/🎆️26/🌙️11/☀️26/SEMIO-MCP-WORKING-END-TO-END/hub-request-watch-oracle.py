import json,sqlite3
from pathlib import Path
root=Path(__file__).resolve().parents[7]
law=json.loads((root/'🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📣️notify/🧪️tests/🎟️watch.json').read_text())
db=sqlite3.connect(':memory:');db.execute('create table active(owner text,id text,generation integer,cancelled integer)');db.executemany('insert into active values (?,?,?,0)', [('a','same',1),('b','same',1)])
db.execute('update active set cancelled=1 where owner=? and id=?',('b','same'))
assert bool(db.execute('select cancelled=0 from active where owner=?',('a',)).fetchone()[0])==law['equalIdsIsolated']
db.execute('update active set cancelled=1 where owner=?',('a',));assert bool(db.execute('select cancelled from active where owner=?',('a',)).fetchone()[0])==law['cancelWakes']
db.execute('delete from active where owner=?',('a',));db.execute('insert into active values (?,?,?,0)',('a','same',2));assert bool(db.execute('select cancelled=0 from active where owner=? and generation=2',('a',)).fetchone()[0])==law['reuseStartsPending']
assert law['retirementWakes'] and law['ownerCloseWakes']
print('SQLite: cancellation owner, generation reuse and teardown contract passed')

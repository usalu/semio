import json, sqlite3
from pathlib import Path
root=Path(__file__).resolve().parents[7]
p=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/📖️folder-pair/🧪️tests/ingress-cuts.json'
law=json.loads(p.read_text());db=sqlite3.connect(':memory:')
db.execute('create table cuts(id integer primary key, staged boolean, backing boolean, copied integer, verified boolean)')
db.executemany('insert into cuts values (?,?,?,?,?)',[(0,0,0,0,0),(1,1,0,0,0),(2,1,1,0,0),(3,1,1,law['partialBytes'],0),(4,0,1,law['sprBytes'],1)])
assert [r[0] for r in db.execute('select id from cuts order by id')]==law['cuts']
assert db.execute('select count(*) from cuts where verified=0 and copied>=?',(law['sprBytes'],)).fetchone()[0]==0
assert law['foreignAccepted'] is False and law['originalCloseTerminal'] is True
print('SQLite: five source-owned ingress cut invariants passed')

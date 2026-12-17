import json, sqlite3
from pathlib import Path
root=Path(__file__).resolve().parents[7]
f=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/📖️folder-pair/🗂️history-decode/🧪️tests/🔣️.json'
corpus=json.loads(f.read_text());db=sqlite3.connect(':memory:')
db.execute('create table original(operation integer,generation integer,source integer,address integer,extent integer,range_start integer,authority text)')
db.execute('insert into original values (1,2,3,4,5,0,'none')')
for row in corpus['cases']:
 values=tuple(row[k] for k in ('operation','generation','source','address','extent'))+(row.get('rangeStart',0),json.dumps(row['authority']) if 'authority' in row else 'none')
 accepted=db.execute('select count(*) from original where operation=? and generation=? and source=? and address=? and extent=? and range_start=? and authority=?',values).fetchone()[0]==1
 assert accepted==row['accepted'],row['id']
assert all(corpus['laws'].values())
print('SQLite: eight exact source/byte identity cases passed')

from pathlib import Path
import json,sqlite3
v=json.loads(Path(__file__).with_name('bim-bound-pure-wire.vectors.json').read_text())
db=sqlite3.connect(':memory:')
db.execute('create table owners(id integer primary key, bytes blob, recipient integer, source text)')
db.executemany('insert into owners values(?,?,?,?)',[(1,bytes(v['bytes']),17,'p1'),(2,bytes(v['bytes']),17,'p1')])
query=lambda sql,params: bool(db.execute(sql,params).fetchone()[0])
assert query('select exists(select 1 from owners where id=? and recipient=?)',(1,17))==v['sameOwner']
assert query('select exists(select 1 from owners a join owners b on a.id=b.id where a.id=? and b.id=? and a.bytes=b.bytes)',(1,2)) == v['substituteOwner']
assert query('select exists(select 1 from owners where id=? and recipient=?)',(1,18))==v['foreignRecipient']
assert query('select exists(select 1 from owners where id=? and source=?)',(1,'p2'))==v['foreignSource']
assert v['deniedMovesBuffer'] is False and v['nonPureOwner'] is False
assert all(cut>=0 for cut in v['cancelAfter'])
print('checked bound owner and recipient fixture with SQLite')

from pathlib import Path
import json
import sqlite3
v=json.loads(Path(__file__).with_name('bim-pure-loan.vectors.json').read_text())
db=sqlite3.connect(':memory:')
db.execute('create table owners(id integer primary key, bytes blob, active integer, decoder integer)')
db.executemany('insert into owners values(?,?,?,?)', [(1,b'123',1,7),(2,b'123',1,7)])
query=lambda sql,params: bool(db.execute(sql,params).fetchone()[0])
assert query('select exists(select 1 from owners where id=? and active=1)',(1,)) == v['sameOwnerStable']
assert query('select exists(select 1 from owners a join owners b on a.id=b.id where a.id=1 and b.id=2 and a.bytes=b.bytes)',()) == v['substituteEqualBytes']
assert (not query('select exists(select 1 from owners where id=1 and active=0)',())) == v['retireOnlyAfterRelease']
assert query('select exists(select 1 from owners where id=1 and active=1 and decoder=?)',(8,)) == v['wrongDecoderAccepted']
print('checked 4 owner-loan vector assertions against SQLite')

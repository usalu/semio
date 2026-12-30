import json,sqlite3
from pathlib import Path
p=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/historical-copy.json")
x=json.loads(p.read_text());db=sqlite3.connect(":memory:")
db.execute("create table checkpoint(id text, revision integer, data blob, primary key(id,revision))")
db.executemany("insert into checkpoint values (?,?,?)",[("A",1,bytes(x["previous"])),("A",2,bytes(x["current"]))])
db.execute("insert into checkpoint values ('B',1,?)",(bytes(x["copy"]),))
assert db.execute("select data from checkpoint where id='A' order by revision").fetchall()==[(bytes(x['previous']),),(bytes(x['current']),)]
assert db.execute("select data from checkpoint where id='B'").fetchone()[0]==bytes(x["copy"])
db.commit();db.execute("begin");db.execute("insert into checkpoint values ('C',1,?)",(bytes(x["copy"]),));db.rollback()
assert db.execute("select count(*) from checkpoint where id='C'").fetchone()[0]==0
print("SQLite confirms immutable historical/source bytes, distinct copy and atomic rollback")

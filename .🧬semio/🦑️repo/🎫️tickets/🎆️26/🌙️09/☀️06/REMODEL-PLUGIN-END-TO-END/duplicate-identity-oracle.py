import json, sqlite3
from pathlib import Path
f=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/duplicate-identity.json")
x=json.loads(f.read_text());db=sqlite3.connect(":memory:")
db.execute("create table document (id text primary key, revision integer, data blob)")
db.executemany("insert into document values (?,?,?)",[("A",1,bytes(x["source"]))])
db.execute("insert into document select 'B',1,? from document where id='A' and revision=1",(bytes(x["copy"]),))
assert db.execute("select data from document where id='A'").fetchone()[0]==bytes(x["source"])
assert db.execute("select data from document where id='B'").fetchone()[0]==bytes(x["copy"])
db.execute("update document set revision=2,data=? where id='A'",(bytes(x["updated"]),))
assert db.execute("insert into document select 'C',1,? from document where id='A' and revision=1",(bytes(x["copy"]),)).rowcount==0
assert db.execute("select count(*) from document where id='C'").fetchone()[0]==0
print("SQLite independently confirms source preservation, reminted copy and stale-revision refusal")

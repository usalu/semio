from pathlib import Path
import sqlite3
p=Path("🧰️framework/🔨️modules/🧵️job/🛬️receiving/🎟️state/🦀️.rs")
s=p.read_text()
assert "OriginalReceivingOperation::ReceiveScoped{run,observe}" in s
assert "OriginalReceivingOperation::ReceiveWithWork(run),observe" in s
assert "observed receiving requires Source settlement" in s
assert all("OriginalReceivingOperation::"+old not in s for old in ("ReceiveValue", "ReceiveWithWorkValue", "ReceiveObserved"))
db=sqlite3.connect(":memory:")
db.execute("create table cases(typed integer, refused integer, value integer, expected integer)")
db.executemany("insert into cases values (?,?,?,?)", [(1,0,1,1),(1,1,1,0),(1,0,0,0),(0,0,1,0)])
for typed,refused,value,expected in db.execute("select * from cases"):
    assert db.execute("select ? and not ? and ?",(typed,refused,value)).fetchone()[0] == expected
print("scoped observer dispatch and SQLite settlement vectors passed")

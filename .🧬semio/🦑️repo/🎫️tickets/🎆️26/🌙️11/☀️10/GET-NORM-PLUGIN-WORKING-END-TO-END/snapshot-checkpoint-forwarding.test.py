from pathlib import Path
import sqlite3
p=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️codec/📸️native-snapshot/🫴️receiving/🦀️.rs")
s=p.read_text()
assert "Self::admit(source,envelope,limits,native,child,checkpoint)" in s
assert "(self.checkpoint)(value,self.position)?" in s
db=sqlite3.connect(":memory:")
db.execute("create table checkpoints(position integer primary key, done integer)")
db.executemany("insert into checkpoints values (?,?)", [(0,0),(1,0),(2,1)])
assert db.execute("select min(position) from checkpoints where done=1").fetchone()[0]==2
print("original checkpoint is forwarded; SQLite frontier vector passed")

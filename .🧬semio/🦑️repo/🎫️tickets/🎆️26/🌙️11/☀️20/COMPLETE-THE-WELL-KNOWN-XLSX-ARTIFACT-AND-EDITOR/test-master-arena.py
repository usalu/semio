from pathlib import Path
import subprocess,sqlite3,hashlib
t=Path(__file__).parent.resolve()
out=t/"🗑️generated/master-arena"
out.mkdir(parents=True,exist_ok=True)
candidate=t/"master-arena-transaction.rs"
(out/"fixture.rs").write_text((t/"master-arena-harness.rs").read_text().replace("__CANDIDATE__",str(candidate)))
rustc=next((Path.home()/".rustup/toolchains").glob("nightly*"))/"bin"/"rustc"
subprocess.run([str(rustc),"--edition=2021",str(out/"fixture.rs"),"-o",str(out/"fixture")],check=True)
subprocess.run([str(out/"fixture")],check=True)
db=sqlite3.connect(":memory:")
db.execute("create table node(id integer primary key)")
db.execute("create table edge(parent integer, slot integer, child integer, unique(parent,slot))")
db.execute("insert into node values(0)")
db.execute("insert into node values(1)")
assert db.execute("select count(*) from edge").fetchone()[0]==0
db.execute("insert into edge values(0,3,1)")
db.execute("insert into node values(2)")
db.execute("delete from node where id=2")
assert db.execute("select parent,slot,child from edge").fetchall()==[(0,3,1)]
assert db.execute("select id from node order by id").fetchall()==[(0,),(1,)]
print("independent SQLite publication and rollback oracle passed")
print("candidate sha256",hashlib.sha256(candidate.read_bytes()).hexdigest())

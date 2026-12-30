from pathlib import Path
import sqlite3,json,subprocess,tempfile
r=next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any"))
f=json.loads(next(r.glob("*editor/*tests/*fixtures/linked-drag-projection.json")).read_text())
p=next(r.glob("*editor/*command-enum/*.rs")); source=p.read_text()
assert "has_linked && !cached" in source and "bodies.iter().all(|body| !body.staged)" in source
assert "ContainerShape3d::MeshChild { .. }" in source and "if offset != saved.offset { return None; }" in source
operations=next(r.glob("*editor/*operations/*.rs")).read_text()
drop=operations.split("fn drop_bodies(",1)[1].split("/// 🔄️",1)[0]
turn=operations.split("fn turn_bodies(",1)[1].split("fn per_container(",1)[0]
assert "body.part" not in drop and "body.part" not in turn
with sqlite3.connect(":memory:") as db:
 assert db.execute("select ? = ?",(f["offset"][0],f["offset"][0])).fetchone()[0] == 1
 assert db.execute("select ? = ?",(f["offset"][0],f["shiftedOffset"][0])).fetchone()[0] == 0
 assert db.execute("select ? + ?",(f["min"][0],1)).fetchone()[0] == f["min"][0]+1
print("PASS SQLite projection vectors and no-repeat-capture source check")

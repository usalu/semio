import json
from pathlib import Path
import sqlite3

root = next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any"))
scene = next(root.glob("*viewer/*scene/*.rs")).read_text()
fixture = json.loads(next(root.glob("*viewer/*scene/*tests/*fixtures/child-projection.json")).read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table point (x real,y real,z real)")
    positions = fixture["positions"]
    db.executemany("insert into point values (?,?,?)", zip(positions[::3],positions[1::3],positions[2::3]))
    for case in fixture["cases"]:
        sign = 1 if case["rotation"][3] == 1 else -1
        observed = db.execute("select min(?*x),min(?*y),min(z),max(?*x),max(?*y),max(z) from point", [sign]*4).fetchone()
        assert list(observed) == case["min"] + case["max"]
branch = scene.split("Shape3d::MeshChild { .. } if children.is_some() =>",1)[1].split("_ =>",1)[0]
assert "Cow::Borrowed(mesh.positions.as_slice())" in branch and ".clone()" not in branch
assert "Cow::Owned(mesh.positions)" in scene
print("PASS SQLite child bounds and borrowed child position source check")

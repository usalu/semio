from pathlib import Path
import sqlite3,json
r=next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any"))
f=json.loads(next(r.glob("*tests/*fixtures/*.json")).read_text())
c=next(case for case in f["cases"] if case["mutation"]["mutation"]=="setContainerMetadata")
op=c["mutation"]; base=next(row for row in f["base"]["containers"] if row["id"]==op["id"])
with sqlite3.connect(":memory:") as db:
 db.execute("create table part(id text primary key, metadata text, geometry text, quantity integer, obstacles text)")
 encode=lambda v:json.dumps(v,sort_keys=True,separators=(",",":"))
 db.execute("insert into part values(?,?,?,?,?)",(base["id"],encode(op["expected"]),encode(base["shape"]),base["quantity"],encode(base["obstacles"])))
 db.execute("update part set quantity=quantity+1 where id=?",(op["id"],))
 assert db.execute("update part set metadata=? where id=? and metadata=?",(encode(op["metadata"]),op["id"],encode(op["expected"]))).rowcount==1
 meta,geometry,quantity=db.execute("select metadata,geometry,quantity from part").fetchone()
 assert json.loads(meta)==op["metadata"] and json.loads(geometry)==base["shape"] and quantity==base["quantity"]+1
 assert db.execute("update part set metadata=? where id=? and metadata=?",(encode(op["metadata"]),op["id"],encode(op["expected"]))).rowcount==0
 assert db.execute("update part set metadata=? where id=? and metadata=?",(encode(op["expected"]),op["id"],encode(op["metadata"]))).rowcount==1
 assert db.execute("select geometry,quantity from part").fetchone()==(geometry,quantity)
 assert db.execute("select obstacles from part").fetchone()[0]==encode(base["obstacles"])
assert "positions" not in encode(op) and "indices" not in encode(op) and "obstacles" not in encode(op) and "shape" not in encode(op)
print("PASS SQLite metadata CAS, independent quantity/geometry and undo")

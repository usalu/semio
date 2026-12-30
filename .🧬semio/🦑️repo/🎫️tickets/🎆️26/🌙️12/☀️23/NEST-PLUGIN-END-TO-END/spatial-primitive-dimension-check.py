from pathlib import Path
import sqlite3,json
r=next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any"))
f=json.loads(next(r.glob("*editor/*tests/*fixtures/primitive-target-dimensions.json")).read_text())
with sqlite3.connect(":memory:") as db:
 for c in f["cases"]:
  original=[10,20,30] if c["kind"]=="box" else [5,30]
  index=({"width":0,"depth":1,"height":2} if c["kind"]=="box" else {"radius":0,"height":1})[c["field"]]
  actual=[db.execute("select case when ? = ? then ? else ? end",(i,index,c["value"],value)).fetchone()[0] for i,value in enumerate(original)]
  assert actual==c["expected"]
with sqlite3.connect(":memory:") as db:
 db.execute("create table target(width real, label text, cost real)")
 db.execute("insert into target values (10,'before',0)")
 db.execute("update target set label='peer', cost=7")
 assert db.execute("update target set width=12 where width=10").rowcount == 1
 assert db.execute("select width,label,cost from target").fetchone()==(12,"peer",7)
 assert db.execute("update target set width=14 where width=10").rowcount == 0
 assert db.execute("update target set width=10 where width=12").rowcount == 1
 assert db.execute("select width,label,cost from target").fetchone()==(10,"peer",7)
print("PASS SQLite primitive dimension fixture and guarded peer/inverse cases")

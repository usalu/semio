from pathlib import Path
import sqlite3,json
r=next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any"))
f=json.loads(next(r.glob("*editor/*tests/*fixtures/guarded-transform.json")).read_text())
for name,accepted in [("base",True),("peer",False)]:
 with sqlite3.connect(":memory:") as db:
  db.execute("create table placement(id text, copy int, x int, primary key(id,copy))")
  db.executemany("insert into placement values (:id,:copy,:x)",f[name]); db.commit()
  try:
   with db:
    for c in f["changes"]:
     row=db.execute("update placement set x=? where id=? and copy=? and x=?",(c["replacement"],c["id"],c["copy"],c["expected"]))
     if row.rowcount != 1: raise ValueError("conflict")
  except ValueError: pass
  actual=[dict(id=id,copy=copy,x=x) for id,copy,x in db.execute("select id,copy,x from placement order by id,copy")]
  assert actual==(f["after"] if accepted else f[name])
print("PASS SQLite grouped compare-and-swap and rollback")

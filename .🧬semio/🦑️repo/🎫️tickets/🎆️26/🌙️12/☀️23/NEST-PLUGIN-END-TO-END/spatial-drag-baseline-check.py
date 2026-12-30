from pathlib import Path
import sqlite3,json
r=next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any"))
f=json.loads(next(r.glob("*editor/*tests/*fixtures/drag-peer-baseline.json")).read_text())
with sqlite3.connect(":memory:") as db:
 db.execute("create table prior(id text, copy int, target text, x real, pinned int)")
 db.execute("create table current(id text, copy int, target text, x real, pinned int)")
 db.execute("create table selected(id text, copy int)")
 db.executemany("insert into prior values (:id,:copy,:target,:x,:pinned)",f["baseline"])
 db.executemany("insert into selected values (:id,:copy)",f["selected"])
 for case in f["cases"]:
  db.execute("delete from current"); db.executemany("insert into current values (:id,:copy,:target,:x,:pinned)",case["rows"])
  conflicts=db.execute("select count(*) from selected s left join prior p using(id,copy) left join current c using(id,copy) where (p.id is null)!=(c.id is null) or (p.id is not null and c.id is not null and (p.target!=c.target or p.x!=c.x))").fetchone()[0]
  assert (conflicts==0)==case["accepted"],case["name"]
print("PASS SQLite drag baseline cases")

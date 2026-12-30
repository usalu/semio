from pathlib import Path
import json, sqlite3
r=next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any"))
f=json.loads(next(r.glob("*viewer/*scene/*tests/*fixtures/unresolved-report.json")).read_text())
with sqlite3.connect(":memory:") as db:
 db.execute("create table parts (id text, quantity integer, mass real)")
 db.executemany("insert into parts values (:id,:quantity,:mass)",f["parts"])
 db.execute("create table placements (part text, copy integer, target text, target_copy integer)")
 db.executemany("insert into placements values (:part,:copy,:target,:targetCopy)",f["placements"])
 count, mass = db.execute("select count(*),sum(parts.mass) from placements join parts on part=parts.id").fetchone()
 total = db.execute("select sum(quantity) from parts").fetchone()[0]
 targets = db.execute("select count(*) from (select distinct target,target_copy from placements)").fetchone()[0]
 assert dict(placed=count,unplaced=total-count,usedContainers=targets,mass=mass)==f["expected"]
print("PASS SQLite authored report totals")

from pathlib import Path
import sqlite3,json
r=next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any"))
f=json.loads(next(r.glob("*viewer/*scene/*tests/*fixtures/table-counts.json")).read_text())
with sqlite3.connect(":memory:") as db:
 db.execute("create table placements (part text, copy integer, target text, target_copy integer)")
 db.executemany("insert into placements values (:part,:copy,:target,:targetCopy)",f["placements"])
 parts=[str(db.execute("select count(*) from placements where part=?",(x["id"],)).fetchone()[0])+"/"+str(x["quantity"]) for x in f["parts"]]
 targets=[str(db.execute("select count(distinct target_copy) from placements where target=?",(x["id"],)).fetchone()[0])+"/"+str(x["quantity"]) for x in f["containers"]]
 assert parts==f["partCounts"] and targets==f["containerCounts"]
s=next(r.glob("*viewer/*scene/*tables/*.rs")).read_text()
assert "placements.iter().filter(|row| row.part_id == part.id)" not in s
assert "document.placements.iter().filter(|row| row.container_id == container.id)" not in s
print("PASS SQLite table counts and single-pass source checks")

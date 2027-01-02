import json
from pathlib import Path
import sqlite3

law = json.loads(Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🧪️tests/🧫️fixtures/🗺️canvas-manifest/🔣️.json").read_text())["vectorPublication"]
db = sqlite3.connect(":memory:")
limit, target = law["layers"], law["target"]
db.execute(f"create table record (slot integer primary key check(slot >= 0 and slot < {limit}), x integer, bytes integer)")
db.executemany("insert into record values (?,0,?)", ((slot,law["recordBytes"]) for slot in range(limit)))
rows = "select slot,x,bytes from record order by slot"
original = db.execute(rows).fetchall()
db.execute("savepoint invalid_patch")
db.execute("update record set x=? where slot=?", (law["position"],target))
try:
    db.execute("insert into record values (?,0,0)", (limit,))
except sqlite3.IntegrityError:
    db.execute("rollback to invalid_patch")
else:
    raise AssertionError("out-of-range group must be refused")
db.execute("release invalid_patch")
assert db.execute(rows).fetchall() == original

db.execute("update record set x=?,bytes=? where slot=?", (law["position"],law["splitBytes"],target))
db.execute("update record set x=1 where slot=?", (limit-1,))
bounds = db.execute("""select min(slot),max(slot)+1 from record
    group by case when slot<? then 0 when slot=? then 1 else 2 end order by min(slot)""", (target,target)).fetchall()
assert bounds == [(0,target),(target,target+1),(target+1,limit)]
db.execute("update record set x=?,bytes=? where slot=?", (law["repeatPosition"],law["recordBytes"],target))
assert db.execute("select x from record where slot in (?,?) order by slot", (target,limit-1)).fetchall() == [(law["repeatPosition"],),(1,)]

sql = "select json_group_array(json_object('id','layer-'||slot,'x',x)) from (select slot,x from record order by slot)"
current = json.loads(db.execute(sql).fetchone()[0])
assert current == [{"id":f"layer-{slot}","x": law["repeatPosition"] if slot==target else int(slot==limit-1)} for slot in range(limit)]
print("SQLite confirms rejected patch isolation, split ordering, and the complete revised picture")

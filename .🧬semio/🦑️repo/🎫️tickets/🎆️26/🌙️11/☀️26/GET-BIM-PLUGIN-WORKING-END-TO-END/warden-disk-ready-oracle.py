import json,sqlite3,sys
from pathlib import Path
rows=json.loads(Path(sys.argv[1]).read_text())["cases"]
db=sqlite3.connect(":memory:")
db.execute("create table cases(id text, identity integer, seal integer, policy integer, disk_factory integer, disk_facts integer, disk_tick integer, disk_schema integer, digest integer, exclusive_gate integer)")
for row in rows: db.execute("insert into cases values(?,?,?,?,?,?,?,?,?,?)",tuple(row[k] for k in ("id","identity","seal","policy","disk_factory","disk_facts","disk_tick","disk_schema","digest","exclusive_gate")))
out={name:verdict for name,verdict in db.execute("select id,case when identity*seal*policy*disk_factory*disk_facts*disk_tick*disk_schema*digest*exclusive_gate=1 then \"ready\" else \"reject\" end from cases")}
Path(sys.argv[2]).parent.mkdir(parents=True,exist_ok=True)
Path(sys.argv[2]).write_text(json.dumps(out,sort_keys=True)+"\n")
print(json.dumps({"cases":len(out),"oracle":"sqlite"}))

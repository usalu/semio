from pathlib import Path
import json, sqlite3
x=json.loads(Path(__file__).with_name("warden-attribution-dec13.json").read_text())
db=sqlite3.connect(":memory:")
db.execute("create table process(pid integer primary key, parent integer, mb integer)")
db.executemany("insert into process values(:pid,:parent,:megabytes)",x["rows"])
child=db.execute("with recursive d(pid,mb) as (select pid,mb from process where pid=? union all select p.pid,p.mb from process p join d on p.parent=d.pid) select sum(mb) from d",(x["grant"],)).fetchone()[0]
total=db.execute("select sum(mb) from process").fetchone()[0]
assert (total,total-child,child)==(x["total"],x["expectedParent"],x["expectedChild"])
print("SQLite subtree accounting passed")

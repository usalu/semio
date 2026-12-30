import json
import sqlite3
from pathlib import Path
cases=json.loads(Path(__file__).with_name("draft-frontier-cases.json").read_text())["cases"]
db=sqlite3.connect(":memory:")
for c in cases:
    db.execute("drop table if exists r")
    db.execute("create table r (i integer, before_text text, before_rev text, after_text text, after_rev text)")
    db.executemany("insert into r values (?,?,?,?,?)",[(i,*r["base"],*r["published"]) for i,r in enumerate(c["receipts"])])
    ok=db.execute("""select count(*)>0 and
      min(case when i=0 then before_text=? and before_rev=?
        else exists(select 1 from r prev where prev.i=r.i-1 and prev.after_text=r.before_text and prev.after_rev=r.before_rev) end)
      and max(case when i=(select max(i) from r) then after_text=? and after_rev=? else 0 end) from r""",
      (*c["base"],*c["current"])).fetchone()[0]
    assert (c["current"][0] if ok else c["base"][0])==c["expect"],c["id"]
print(f"SQLite exact receipt frontier: {len(cases)} cases")

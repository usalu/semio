import json,sqlite3
from pathlib import Path
root=Path(__file__).parent
data=json.loads((root/"text-owner-cases.json").read_text())
obs={r["id"]:r for r in json.loads((root/"🗑️generated/text-window/owner-observed.json").read_text())}
db=sqlite3.connect(":memory:")
db.execute("create table owner(token text primary key,target text)")
for c in data["cases"]:
    db.execute("delete from owner")
    accepted=0
    for s in c["steps"]:
        if s["op"]=="enter":
            db.execute("delete from owner")
            db.execute("insert into owner values(?,?)",(s["token"],s["target"]))
        elif s["op"]=="reset": db.execute("delete from owner")
        elif s["op"]=="release": db.execute("delete from owner where token=?",(s["token"],))
        elif s["op"]=="action": accepted+=db.execute("select count(*) from owner where token=?",(s["token"],)).fetchone()[0]
    row=db.execute("select target from owner").fetchone()
    target=row[0] if row else None
    assert (target,accepted)==(obs[c["id"]]["target"],obs[c["id"]]["accepted"])
print("SQLite hypothetical lease oracle:",len(data["cases"]),"cases passed")

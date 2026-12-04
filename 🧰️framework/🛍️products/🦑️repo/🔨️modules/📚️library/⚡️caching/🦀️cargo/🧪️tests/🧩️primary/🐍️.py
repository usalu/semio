"""🧩 Independent SQLite oracle for primary component grouping."""
import json,sqlite3,sys
f=json.load(sys.stdin); db=sqlite3.connect(":memory:")
db.execute("create table members(name text, groupid integer)")
for n in f["workspaces"][0]["packages"]: db.execute("insert into members values (?,?)",(n,0 if n in f["groups"][0]["members"] else 1))
out=[]
for case in f["cases"]:
 sel=case["selected"] or f["workspaces"][0]["packages"]
 if case.get("default"): out.append([sorted(sel)]);continue
 groups=[]
 for group in (0,1):
  names=[r[0] for r in db.execute("select name from members where groupid=? order by name",(group,)) if r[0] in sel]
  if names: groups.append(names)
 out.append(groups)
print(json.dumps(out))

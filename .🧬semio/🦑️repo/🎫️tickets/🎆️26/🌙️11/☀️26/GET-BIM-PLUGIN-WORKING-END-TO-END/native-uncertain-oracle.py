import json,sqlite3,sys
from pathlib import Path
rows=json.loads(Path(sys.argv[1]).read_text())["cases"];db=sqlite3.connect(":memory:");db.execute("create table x(id text,rev integer,obs integer,unc integer,side integer)")
for x in rows:db.execute("insert into x values(?,?,?,?,?)",(x["id"],x["revision"],x["observed"],x["uncertain"],x["sidecar"]))
out={i:{"uncertain":bool(u),"sidecar":bool(s)} for i,u,s in db.execute("select id,case when rev is not null and obs is null then 1 else unc end,case when rev is null and unc=0 and side=1 then 1 else 0 end from x")};Path(sys.argv[2]).parent.mkdir(parents=True,exist_ok=True);Path(sys.argv[2]).write_text(json.dumps(out));print(json.dumps({"cases":len(out),"oracle":"sqlite"}))

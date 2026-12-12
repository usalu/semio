import json,sqlite3,sys
from pathlib import Path
rows=json.loads(Path(sys.argv[1]).read_text())["cases"];db=sqlite3.connect(":memory:");db.execute("create table cases(id text, ep integer, es integer, eb integer, bp integer, bs integer, bb integer, ap integer, ast integer, ab integer, complete integer, cancelled integer, mb integer)")
for x in rows:
 e,b,a=x["expected"],x["before"],x["after"];db.execute("insert into cases values(?,?,?,?,?,?,?,?,?,?,?,?,?)",(x["id"],e["pid"],e["startMs"],e["bootAtMs"],b["pid"],b["startMs"],b["bootAtMs"],a["pid"],a["startMs"],a["bootAtMs"],x["complete"],x["cancelled"],x["megabytes"]))
out=dict(db.execute("select id,case when complete=1 and cancelled=0 and ep>0 and es>0 and eb>0 and ep=bp and ep=ap and es=bs and es=ast and eb=bb and eb=ab and mb between 0 and 9007199254740991 then mb else null end from cases"));Path(sys.argv[2]).parent.mkdir(parents=True,exist_ok=True);Path(sys.argv[2]).write_text(json.dumps(out,sort_keys=True));print(json.dumps({"cases":len(out),"oracle":"sqlite"}))

import json,sqlite3,sys,re
f=json.load(sys.stdin);db=sqlite3.connect(":memory:");out={}
for r in f["cases"]:
 validsha=bool(re.fullmatch(r"[0-9a-fA-F]{64}",r.get("sha") or ""));conflict=any(x=="--js-flags" or x.startswith("--js-flags=") for x in r["args"])
 out[r["id"]]=db.execute("select case when ? is null then 'default' when ?='0' and ?='1' and ?='house' and ?='gbxml' and ? and not ? and not ? then 'disabled' else 'refuse' end",(r["tier"],r["tier"],r["guard"],r["example"],r["format"],validsha,r["viewer"],conflict)).fetchone()[0]
json.dump(out,sys.stdout)

import json, sqlite3, sys
f=json.load(sys.stdin)
db=sqlite3.connect(":memory:")
db.execute("create table kind(id text,body text,family text,ord integer)")
for index,k in enumerate(f["kinds"]):db.execute("insert into kind values (?,?,?,?)",(k["id"],k["bodyKey"],k["surfaceKind"],index))
out={}
for c in f["cases"]:
    db.execute("drop table if exists mounted")
    db.execute("create table mounted(id text)")
    db.executemany("insert into mounted values (?)",[(x,) for x in c["mounted"]])
    out[c["id"]]=[r[0] for r in db.execute("select distinct body from kind where family in ('board-2d','canvas-2d','world-3d','paint-2d','text-editor') and exists (select 1 from mounted where mounted.id=kind.id) order by ord")]
request=f["refresh"]["request"]
db.execute("create table surface(body text,family text,ord integer)")
for index,(family,target) in enumerate([("window",t) for t in request["windows"]]+[("panel",t) for t in request["panels"]]):db.execute("insert into surface values (?,?,?)",(target["bodyKey"],family,index))
out["refresh"]=[[body,family=="window"] for body,family in db.execute("select body,family from surface order by ord")]
print(json.dumps(out))

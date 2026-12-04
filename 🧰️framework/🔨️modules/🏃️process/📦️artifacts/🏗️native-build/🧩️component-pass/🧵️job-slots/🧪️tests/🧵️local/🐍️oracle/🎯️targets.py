"""🎯 Independent SQLite and Python oracle for target-specific component forecasts."""
import json, math, sqlite3, sys
f=json.load(sys.stdin)
db=sqlite3.connect(":memory:")
db.execute("create table history (crate text, target text, profile text, types text, peak integer)")
for row in f["history"]:
 identity,target,profile,types=row["key"].split("|")
 db.execute("insert into history values (?,?,?,?,?)",(identity.split("@")[1],target,profile,types,row["peak"]))
def q(values, p):
 values=sorted(values); v=(len(values)-1)*p; i=int(v)
 return values[i]+(values[math.ceil(v)]-values[i])*(v-i)
def calc(c):
 rows=db.execute("select crate,peak from history where target=? and profile='release' and types='cdylib'",(c["target"],)).fetchall()
 family=[v for _,v in rows]
 cold=6144 if len(family)<3 else math.ceil(q(family,.9)*1.15)
 peaks=[math.ceil(q([v for k,v in rows if k==name],.95)*1.15) if any(k==name for k,_ in rows) else cold for name in c["packages"]]
 return sum(sorted(peaks,reverse=True)[:c["units"]])
print(json.dumps([calc(c) for c in f["cases"]]))

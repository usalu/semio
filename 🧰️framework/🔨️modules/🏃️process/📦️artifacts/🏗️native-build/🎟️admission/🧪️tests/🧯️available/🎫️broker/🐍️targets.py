"""🎯 Independent SQLite model for broker target pools."""
import json, math, sqlite3, sys
f=json.load(sys.stdin); db=sqlite3.connect(":memory:")
db.execute("create table finals(target text, peak integer)")
for row in f["history"]:
 db.execute("insert into finals values (?,?)",(row["key"].split("|")[1],row["peak"]))
def predict(c):
 values=[x[0] for x in db.execute("select peak from finals where target=? order by peak",(c["target"],))]
 if len(values)<3:return 6144
 p=(len(values)-1)*0.5; i=int(p)
 return math.ceil((values[i]+(values[math.ceil(p)]-values[i])*(p-i))*1.15)
print(json.dumps([predict(c) for c in f["brokerCases"]]))

import json,sqlite3,sys
f=json.load(sys.stdin);db=sqlite3.connect(":memory:");result={}
for case in f["cases"]:
 peak=0;pending=False;last=None;counts=[]
 for step in case["steps"]:
  count=0
  for _ in range(step["repeat"]):
   live=step["live"];raised=live>peak;peak=max(peak,live)
   if raised:pending=True
   drained=live==0 and pending
   if drained:pending=False
   emit=db.execute("select ? or ? or (? and (? is null or ? <> ?))",(raised,drained,step["diagnostics"],last,last,live)).fetchone()[0]
   last=live;count+=bool(emit)
  counts.append(count)
 result[case["name"]]=counts
json.dump(result,sys.stdout)

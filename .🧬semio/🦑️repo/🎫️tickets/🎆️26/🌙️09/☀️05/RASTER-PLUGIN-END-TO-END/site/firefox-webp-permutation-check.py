# 🧭️ Check Firefox orientation placement without mistaking one-level colour differences for rotation errors.
import json,sys
from pathlib import Path
rows=[]
for line in Path(sys.argv[1]).read_text().splitlines():
 try:r=json.loads(line)
 except json.JSONDecodeError:continue
 if isinstance(r,dict) and "orientation" in r:rows.append(r)
assert len(rows)==8
base=next(r for r in rows if r["orientation"]==1)["actual"];w,h=4,2
for row in rows:
 n=row["orientation"];ow,oh=(w,h) if n<=4 else (h,w);out=[]
 for y in range(oh):
  for x in range(ow):
   sx,sy={1:(x,y),2:(w-1-x,y),3:(w-1-x,h-1-y),4:(x,h-1-y),5:(y,x),6:(y,h-1-x),7:(w-1-y,h-1-x),8:(w-1-y,x)}[n];at=(sy*w+sx)*4;out.extend(base[at:at+4])
 assert row["dimensions"]==[ow,oh] and out==row["actual"] and row["delta"]<=1,n
print("all eight exact Firefox permutations and ≤1 Sharp channel difference passed")

"""Independent oracle of the cut booking: each level beyond the one the booking was measured at halves it (rounded up), never below one owner's floor and never above the uncut booking."""
import json,sys,math
doc=json.load(sys.stdin)
out=[]
for c in doc["cases"]:
    m=c["megabytes"]
    if m<=0 or c["level"]<=c["from"]:out.append(m);continue
    out.append(min(m,max(doc["floorMegabytes"],-(-m//2**(c["level"]-c["from"])))))
print(json.dumps(out))

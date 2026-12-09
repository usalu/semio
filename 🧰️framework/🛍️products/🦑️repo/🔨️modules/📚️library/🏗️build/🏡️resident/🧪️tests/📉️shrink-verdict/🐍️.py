"""Independent oracle of the shrink verdict: a measured need (with headroom) above what the host can ever give tracked work shrinks the work by one level per doubling the need is over, never past the last level; an unknown host or the last level never shrinks."""
import json,sys,math
doc=json.load(sys.stdin)
out=[]
for c in doc["cases"]:
    r=c["reachable"]
    if r is None or c["level"]>=doc["levels"]:
        out.append([False,c["level"]]);continue
    wanted=-(-c["need"]*doc["headroomBasisPoints"]//10000)
    if wanted<=r:
        out.append([False,c["level"]]);continue
    d=max(1,math.ceil(math.log2(wanted/r)))
    out.append([True,min(doc["levels"],c["level"]+d)])
print(json.dumps(out))

"""Independent oracle of the batch size: floor((budget - floor - spilled*100/2**20) / peak) within [1, limit]; an unmeasured peak is the declared guess; no room means one owner."""
import json,sys,math
out=[]
for c in json.load(sys.stdin)["cases"]:
    room=c["budgetMegabytes"]-c["floorMegabytes"]-c["spilledOwners"]*100/1048576
    each=c["perOwnerPeakMegabytes"] if c["perOwnerPeakMegabytes"]>0 else c["unmeasuredMegabytes"]
    out.append(1 if room<=0 else max(1,min(c["limit"],math.floor(room/each))))
print(json.dumps(out))

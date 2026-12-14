"""🪢 Independent oracle for the physical capacity of an in-place graph upgrade."""
import json,os
f=json.load(open(os.path.join(os.path.dirname(__file__),"🧫️fixtures","partial.json"),encoding="utf8"))
out={}
for c in f["cases"]:
    capacity=min(f["wanted"],f["held"]+c["spare"])
    eligible=c["pressure"]!="critical" and capacity>=f["minimum"] and capacity>f["reserved"]
    out[c["name"]]={"verdict":"admit" if eligible else "wait","reserved":capacity if eligible else 0}
print(json.dumps(out))

"""🧊️ Independent model of the bound on the charge of a retained graph-plan reservation: until its ramp and the bound have passed the memory a plan reserved but does not hold is charged in full to everyone else, afterwards only a share of what it holds; a request is admitted when it fits the memory above the floor after the charge."""
import json,os
f=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🧫️fixtures","🔣️.json"),encoding="utf8"))
m=f["memory"]
floor=min(f["total"],max(m["floorMinimumMegabytes"],min(m["floorMaximumMegabytes"],f["total"]*m["floorBasisPoints"]//10000)))
def charge(p):
    raw=max(0,p["reserved"]-p["observed"])
    if p["ageSeconds"]*1000>=m["rampMilliseconds"]+f["bound"]["afterRampMilliseconds"]:
        return min(raw,p["observed"]*f["bound"]["basisPoints"]//10000)
    return raw
def verdict(c):
    unrealized=sum(charge(p) for p in c["plans"])
    room=c["available"]-floor-unrealized
    return {"unrealized":unrealized,"verdict":"admit" if f["request"]["fixedMegabytes"]<=room else "wait"}
print(json.dumps({c["name"]:verdict(c) for c in f["cases"]}))

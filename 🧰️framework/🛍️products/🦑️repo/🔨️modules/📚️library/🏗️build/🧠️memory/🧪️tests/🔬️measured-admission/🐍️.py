import json,sys,os
d=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json")))
p=d["policy"]
def admit(r):
    if r["running"]==0: return True
    obs=lambda o:o.get("ageMilliseconds") is not None and o["ageMilliseconds"]>=p["observedRampMilliseconds"]
    def exp(o):
        if not obs(o): return o["estimateMegabytes"]
        return min(o["estimateMegabytes"],-(-o["takenMegabytes"]*(10000+p["observedSlackBasisPoints"])//10000)+p["observedMarginMegabytes"])
    if not r["learned"] and not all(obs(o) for o in r["inflight"]): return False
    rem=sum(max(0,exp(o)-o["takenMegabytes"]) for o in r["inflight"])
    return r["headroomMegabytes"]-rem>=r["estimateMegabytes"]
print(json.dumps([admit(r) for r in d["rows"]]))

"""🪆️ Independent model of the nested lease an ancestor grant gives and of the deadlock of admissions that wait for each other, replayed over the language-agnostic fixture."""
import json,math,os
f=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🧫️fixtures","🔣️.json"),encoding="utf8"))
def lease(c):
    if c["share"] is None:
        return None
    r=c["request"]
    least=r.get("minimumMegabytes",r["fixedMegabytes"]+r["minimumJobs"]*r["perJobMegabytes"])
    wanted=r["fixedMegabytes"]+r["preferredJobs"]*r["perJobMegabytes"]
    rooms=[]
    for a in c["ancestors"]:
        if "lentSinceMs" in a or "nestedIn" in a:
            continue
        drawn=sum(l["reservedMegabytes"] for l in c["ledger"] if l.get("nestedIn")==a["id"])
        rooms.append((-(a["reservedMegabytes"]*c["share"]//10000-drawn),a["id"],a["reservedMegabytes"],a["reservedMegabytes"]*c["share"]//10000-drawn))
    if not rooms:
        return None
    _,ident,granted,free=sorted(rooms)[0]
    if free<least:
        return None
    jobs=r["preferredJobs"] if r["perJobMegabytes"]==0 else min(r["preferredJobs"],max(r["minimumJobs"],(free-r["fixedMegabytes"])//r["perJobMegabytes"]))
    megabytes=min(free,max(least,min(wanted,r["fixedMegabytes"]+jobs*r["perJobMegabytes"])))
    return {"ancestor":ident,"jobs":jobs,"megabytes":megabytes,"granted":granted}
def deadlock(c):
    holders=[g for g in c["ledger"] if "lentSinceMs" not in g and "nestedIn" not in g]
    if not holders:
        return {"kind":"none"}
    stuck={}
    for h in holders:
        under=[w for w in c["waiters"] if h["pid"]>0 and h["pid"] in w["ancestry"]]
        if not under:
            return {"kind":"none"}
        for w in under:
            stuck[w["id"]]=w
    rows=list(stuck.values())
    if any(c["nowMs"]-w["arrivedAtMs"]<c["limitMilliseconds"] for w in rows):
        return {"kind":"none"}
    victim=max(rows,key=lambda w:(w["arrivedAtMs"],w["id"]))
    return {"kind":"refuse","victim":victim["id"],"holders":sorted(h.get("label",h["operation"]) for h in holders),"waiters":sorted(w["id"] for w in rows),"waitedMilliseconds":c["nowMs"]-victim["arrivedAtMs"]}
print(json.dumps({"leases":{c["name"]:lease(c) for c in f["leases"]},"deadlocks":{c["name"]:deadlock(c) for c in f["deadlocks"]}},ensure_ascii=False))

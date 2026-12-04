import json,sys
f=json.load(open(sys.argv[1]));P=f["policy"];A=f["admission"]
B={c["id"]:c["budgetBasisPoints"] for c in P["classes"]}
def live(e,n):return e["leaseUntilMs"] is not None and e["leaseUntilMs"]>n
def ok(e,n):return (not live(e,n)) and (e["cls"]=="scratch" or not e["ownerAlive"])
def tier(e,n):
    if e["cls"]=="scratch":return 0 if n-e["accessMs"]>=P["coldMilliseconds"] else 1
    return 2 if e["cls"]=="receipt" else 3
def key(e):return (e["accessMs"],e["id"])
def plan(entries,cap,ext,need,n):
    free=sorted([e for e in entries if ok(e,n)],key=key);got=[];ids=set()
    def take(e,r):ids.add(e["id"]);got.append([e["id"],r,e["bytes"]])
    for c in ("scratch","receipt","pinned"):
        held=sum(e["bytes"] for e in entries if e["cls"]==c);budget=cap*B[c]//10000
        for e in free:
            if e["cls"]==c and held>budget:take(e,"budget");held-=e["bytes"]
    freed=sum(g[2] for g in got);floor=cap*P["softFloorBasisPoints"]//10000
    used=ext+sum(e["bytes"] for e in entries)-freed
    for e in free:
        if e["id"] not in ids and used>floor and tier(e,n)==0:take(e,"soft-floor");used-=e["bytes"]
    freed=sum(g[2] for g in got)
    rest=sorted([e for e in free if e["id"] not in ids],key=lambda e:(tier(e,n),)+key(e))
    for e in rest:
        if need-freed<=0:break
        take(e,"need");freed+=e["bytes"]
    return {"picks":got,"freed":sum(g[2] for g in got),"short":max(0,need-sum(g[2] for g in got))}
def admit(i):
    need=max(0,i["reserveBytes"]+i["incomingBytes"]-i["freeBytes"],i["usedBytes"]+i["incomingBytes"]-i["capBytes"])
    if need==0:return ("admit","fits",0)
    if i["freeBytes"]-i["incomingBytes"]<int(i["reserveBytes"]*A["hardFloorShare"]):return ("refuse","hard-floor",need)
    return ("admit-evict","evicting",need) if i["evictableBytes"]>=need else ("refuse","nothing-evictable",need)
def reserve(r,n):
    peak=r["nativeLinkBytes"]+r["wasmOutputBytes"];ext=r.get("externalBytes",0)
    used=ext+sum(e["bytes"] for e in r["entries"])+r["reservedBytes"]
    facts=dict(freeBytes=r["freeBytes"]-r["reservedBytes"],reserveBytes=r["reserveBytes"],usedBytes=used,capBytes=r["capBytes"],incomingBytes=peak)
    a,why,need=admit(dict(facts,evictableBytes=float("inf")))
    if why=="fits":return ["start","fits",0,[]]
    if a=="refuse":return ["wait",why,need,[]]
    p=plan(r["entries"],r["capBytes"],ext+r["reservedBytes"],need,n)
    a,why,need=admit(dict(facts,evictableBytes=p["freed"]))
    return ["wait" if a=="refuse" else "reclaim",why,need,[g[0] for g in p["picks"]]]
out={"plans":[plan(c["entries"],c["capBytes"],c.get("externalBytes",0),c["needBytes"],c["nowMs"]) for c in f["plans"]],
 "reservations":[reserve(c,c["nowMs"]) for c in f["reservations"]]}
print(json.dumps(out))

import json,sys
f=json.load(open(sys.argv[1]));p=f["policy"];r=p["retirement"]
def admit(i):
    need=max(0,i["reserveBytes"]+i["incomingBytes"]-i["freeBytes"],i["usedBytes"]+i["incomingBytes"]-i["capBytes"])
    if need==0:return ["admit","fits",0]
    if i["freeBytes"]-i["incomingBytes"]<int(i["reserveBytes"]*p["hardFloorShare"]):return ["refuse","hard-floor",need]
    return ["admit-evict","evicting",need] if i["evictableBytes"]>=need else ["refuse","nothing-evictable",need]
def control(i):
    return i["incomingBytes"]<=p["controlBytes"] and i["freeBytes"]-i["incomingBytes"]>=int(i["reserveBytes"]*p["hardFloorShare"])
def evictable(c):
    if c["census"] is None:return 0
    k=c["census"]
    if c["nowMs"]<k["atMs"] or c["nowMs"]-k["atMs"]>p["censusMaximumMilliseconds"]:return 0
    if c["sweptAtMs"] is not None and c["sweptAtMs"]>=k["atMs"]:return 0
    return k["unreferenced"]+k["expired"]
def stale(c):
    return c["atMs"] is None or c["nowMs"]<c["atMs"] or c["nowMs"]-c["atMs"]>p["usageMaximumMilliseconds"]
def margin(i):
    m=i["capBytes"]*p["marginBasisPoints"]//10000
    if i["usedBytes"]>i["capBytes"] or i["freeBytes"]<i["reserveBytes"]:return "over"
    return "near" if i["usedBytes"]>=i["capBytes"]-m or i["freeBytes"]<i["reserveBytes"]+m else "ok"
def due(i):
    since=float("inf") if i["lastRunMs"] is None else i["nowMs"]-i["lastRunMs"]
    if i["running"] or since<r["cooldownMilliseconds"]:return [False,None]
    if i["usedBytes"] is not None and i["usedBytes"]*10000>=i["capBytes"]*r["highWatermarkBasisPoints"]:return [True,"high-watermark"]
    m=i["capBytes"]*p["marginBasisPoints"]//10000
    if i["freeBytes"] is not None and i["freeBytes"]<i["reserveBytes"]+m:return [True,"reserve"]
    return [True,"interval"] if since>=r["intervalMilliseconds"] else [False,None]
out={"admit":[admit(c["input"]) for c in f["admit"]],"control":[control(c["input"]) for c in f["control"]],"evictable":[evictable(c) for c in f["evictable"]],"stale":[stale(c) for c in f["stale"]],"margin":[margin(c["input"]) for c in f["margin"]],"due":[due(c["input"]) for c in f["due"]]}
print(json.dumps(out))

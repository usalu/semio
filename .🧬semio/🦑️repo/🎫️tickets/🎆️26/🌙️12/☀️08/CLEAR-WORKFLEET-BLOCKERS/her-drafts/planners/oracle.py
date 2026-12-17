"""🐍️ Independent oracle of the HER planners (rcgu, seal, arbiter, image): reads vectors.json and prints the result of every case as JSON."""
import json,sys
INITIAL=67108864
def rcgu(c):
    return [] if c["running"] else [f for f in c["files"] if f.endswith(".rcgu.o") and len(f)>len(".rcgu.o")]
def seal(c):
    if not c["finished"]: return ["evict","unfinished"]
    if c["sharedHas"]: return ["evict","already-shared"]
    if c["seal"]=="ok": return ["evict","sealed-first"]
    return ["evict","emergency-unsealed-loss"] if c["emergency"] else ["keep","seal-failed"]
RANK={"temporary":0,"sealed":1,"image":2}
def arbiter(c):
    need=c["floorBytes"]+sum(c["reserves"].values())-c["hostFreeBytes"]
    if need<=0: return {"status":"ok","plan":[],"missingBytes":0}
    from functools import cmp_to_key
    def cmp(a,b):
        if RANK[a["class"]]!=RANK[b["class"]]: return RANK[a["class"]]-RANK[b["class"]]
        l,r=a["rebuildCostMs"]*b["bytes"],b["rebuildCostMs"]*a["bytes"]
        if l!=r: return -1 if l<r else 1
        if a["lastUseMs"]!=b["lastUseMs"]: return -1 if a["lastUseMs"]<b["lastUseMs"] else 1
        return (a["path"]>b["path"])-(a["path"]<b["path"])
    free=sorted([x for x in c["candidates"] if not x["claimed"]],key=cmp_to_key(cmp))
    got,plan=0,[]
    for x in free:
        if got>=need: break
        plan.append(x["path"]); got+=x["bytes"]
    return {"status":"plan","plan":plan,"missingBytes":0} if got>=need else {"status":"blocked","plan":[],"missingBytes":need-got}
def image(c):
    if c["needBytes"] is None: return {"finding":"storage.image-need-unknown"}
    short=max(0,c["needBytes"]-c["imageBytes"])
    if short==0: return {"finding":None}
    host=max(0,c["needBytes"]+INITIAL-c["imageBytes"])
    return {"finding":"storage.image-below-need","shortBytes":short,"hostBytesNeeded":host,"hostShort":c["hostFreeBytes"]<host}
v=json.load(open(sys.argv[1]))
print(json.dumps({"rcgu":[rcgu(c) for c in v["rcgu"]],"seal":[seal(c) for c in v["seal"]],"arbiter":[arbiter(c) for c in v["arbiter"]],"image":[image(c) for c in v["image"]]}))

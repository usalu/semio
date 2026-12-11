import json,sys
policy=json.load(open(sys.argv[1],encoding="utf8"))["definitions"]["Policy"]["const"]
def plan(state):
    growth=sum(max(0,l["peakBytes"]-l["bytes"]) for l in state["lanes"] if not l["idle"])
    want=state["needBytes"]+policy["reserveBytes"]
    room=state["homeFreeBytes"]-growth
    evict=[]
    for l in sorted((l for l in state["lanes"] if l["idle"] and l["bytes"]>=policy["minimumLaneBytes"]),key=lambda l:(l["lastUsedMs"],l["id"])):
        if room>=want:break
        evict.append(l["id"]);room+=l["bytes"]
    return {"kind":"home" if room>=want else "shard","growthBytes":growth,"evict":evict}
print(json.dumps([plan(s) for s in json.load(sys.stdin)]))

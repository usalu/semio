import json,sys
rules=json.load(open(sys.argv[1]))
rank={name:index for index,name in enumerate(rules["order"])}
def behind(need,have):
    out=[]
    for origin in sorted(need):
        w=need[origin];h=have.get(origin)
        if h is None or h["segment"]<w["segment"] or (h["segment"]==w["segment"] and h["bytes"]<w["bytes"]):out.append(origin)
    return out
def decide(case):
    need,peer,now=case["need"],case["peer"],case["nowMs"]
    if need is None:return {"verdict":"unknown","reason":"unneeded","behind":[]}
    if peer is None or peer.get("cursors") is None:return {"verdict":"unknown","reason":"none","behind":[]}
    age=max(0,(now-peer["wallMs"])//1000)
    if age>rules["maximumAttestationAgeSeconds"]:return {"verdict":"unknown","reason":"stale","behind":[]}
    lag=behind(need,peer["cursors"])
    return {"verdict":"behind","reason":"behind","behind":lag} if lag else {"verdict":"covers","reason":"covers","behind":[]}
def order(case):
    items=case["items"]
    return [x["origin"] for x in sorted(items,key=lambda x:rank[x["verdict"]])]
data=json.load(sys.stdin)
print(json.dumps({"decide":[decide(c) for c in data.get("decide",[])],"order":[order(c) for c in data.get("order",[])]}))

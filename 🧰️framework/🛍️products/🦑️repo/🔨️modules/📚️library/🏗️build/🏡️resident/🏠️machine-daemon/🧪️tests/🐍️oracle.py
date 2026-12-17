import hashlib,json,os,sys
"""Independent model of the machine daemon core (stdin: {policy, tags, endpoints, plans, handovers}; stdout: results)."""
def tag(p,snapshot,owner,state):
    return hashlib.sha256((p["identity"]["salt"]+"\0"+snapshot+"\0"+owner+"\0"+state).encode()).hexdigest()[:p["identity"]["tagLength"]]
def endpoint(p,case):
    t=tag(p,case["snapshot"],case["user"],case.get("state",""));i=p["identity"]
    base=case.get("xdg") or (case.get("tmpdir") or "/tmp").rstrip("/")
    sock=i["socketPrefix"]+t+".sock"
    for d in (base+"/"+i["directoryName"]+"/"+case["user"],base+"/"+i["shortDirectoryPrefix"]+case["user"]):
        if len((d+"/"+sock).encode())<=i["socketMaximumBytes"]:return {"tag":t,"endpoint":d+"/"+sock}
    return {"tag":t,"endpoint":None}
def plan(p,inp):
    b=p["budget"];base=b["daemonBaseBytes"];client=inp["clients"]*b["thinClientBytes"];total=b["totalBytes"]
    avail=total-base-client-b["worktreeFloorBytes"];reads=[];rb=0
    for r in inp["reads"]:
        d=r["declaredBytes"]
        if d>avail:reads.append({"id":r["id"],"verdict":"refuse"})
        elif rb==0 or rb+d<=b["readReserveBytes"]:reads.append({"id":r["id"],"verdict":"admit"});rb+=d
        else:reads.append({"id":r["id"],"verdict":"defer"})
    key=lambda w:(w["lastUsedMilliseconds"],w["id"])
    kept=list(inp["worktrees"]);ev=[]
    idle=sorted([w for w in kept if w["inFlight"]==0 and inp["nowMilliseconds"]-w["lastUsedMilliseconds"]>=b["idleEvictMilliseconds"]],key=key)
    for w in idle:ev.append({"worktree":w["id"],"reason":"idle"})
    kept=[w for w in kept if w not in idle]
    while True:
        warm=sum(w["warmBytes"] for w in kept)
        over=base+client+warm+rb>total or len(kept)>b["maximumWorktrees"]
        cand=sorted([w for w in kept if w["inFlight"]==0],key=key)
        if not over or not cand:break
        ev.append({"worktree":cand[0]["id"],"reason":"pressure"});kept=[w for w in kept if w is not cand[0]]
    warm=sum(w["warmBytes"] for w in kept);used=base+client+warm+rb
    return {"baseBytes":base,"clientBytes":client,"warmBytes":warm,"readBytes":rb,"usedBytes":used,"budgetBytes":total,"fits":used<=total and len(kept)<=b["maximumWorktrees"],"evict":ev,"reads":reads}
def handover(wanted,ds):
    rows=[{"snapshot":d["snapshot"],"action":"retain" if d["snapshot"]==wanted else ("drain" if d["inFlight"]>0 or d.get("clients",0)>0 else "stop")} for d in sorted(ds,key=lambda d:d["snapshot"])]
    return {"start":not any(d["snapshot"]==wanted for d in ds),"rows":rows}
d=json.load(sys.stdin);p=d["policy"]
print(json.dumps({"tags":[tag(p,*c) for c in d["tags"]],"endpoints":[endpoint(p,c) for c in d["endpoints"]],"plans":[plan(p,c) for c in d["plans"]],"handovers":[handover(c["wanted"],c["daemons"]) for c in d["handovers"]]},ensure_ascii=False))

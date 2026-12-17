import json,sys
"""Independent model of the drain rule (stdin: the fixture document; stdout: one result list per decision)."""
def verdict(v):
    out=[]
    for s in sorted(v["services"],key=lambda s:s["generation"]):
        held=s["clients"]>0 or s["inFlight"]>0
        if s["generation"]==v["wanted"]:out.append({"generation":s["generation"],"action":"retain","reason":"wanted","stuck":False});continue
        reason="in-flight" if s["inFlight"]>0 else "clients" if s["clients"]>0 else "unused"
        out.append({"generation":s["generation"],"action":"drain" if held else "stop","reason":reason,"stuck":held and s["stalledMs"]>=v["stallMs"]})
    return out
def scope(v):
    t=v["table"]
    if not t:return {"pids":[v["rootPid"]],"unknown":True}
    rows={r["pid"]:r for r in t};depth={v["rootPid"]:0};order=[v["rootPid"]];changed=True
    while changed:
        changed=False
        for r in t:
            if r["pid"] in depth or r["kind"]=="service" or r["ppid"] not in depth:continue
            depth[r["pid"]]=depth[r["ppid"]]+1;changed=True
            if r["owner"]==v["runId"]:order.append(r["pid"])
    return {"pids":sorted(order,key=lambda p:(-depth[p],p)),"unknown":False}
def retention(v):
    runs={r["generation"] for r in v["runs"]};clients={c["generation"] for c in v["clients"]};keep=[];remove=[];prev=0
    for s in sorted(v["snapshots"],key=lambda s:(-s["promotedAtMs"],s["digest"])):
        d=s["digest"]
        if d==v["current"]:keep.append({"digest":d,"reason":"current"})
        elif d in runs:keep.append({"digest":d,"reason":"run"})
        elif d in clients:keep.append({"digest":d,"reason":"client"})
        elif prev<v["keepPrevious"]:prev+=1;keep.append({"digest":d,"reason":"previous"})
        elif s["unusedMs"]<v["quietMs"]:keep.append({"digest":d,"reason":"young"})
        else:remove.append(d)
    return {"keep":sorted(keep,key=lambda k:k["digest"]),"remove":sorted(remove)}
def stop(v):
    c=sorted(set(v["clients"]));return {"action":"stop" if v["force"] or not c else "refuse","clients":c}
def predecessor(v):
    held=v["busy"]>0 or v["clients"]>0;return {"action":"wait" if held else "ignore","stuck":held and v["progressAgeMs"]>=v["staleMs"]}
d=json.load(sys.stdin)
print(json.dumps({"drainVerdict":[verdict(v) for v in d["drainVerdict"]],"killScope":[scope(v) for v in d["killScope"]],"retention":[retention(v) for v in d["retention"]],"stop":[stop(v) for v in d["stop"]],"predecessor":[predecessor(v) for v in d["predecessor"]],"abandon":["abandon" if v["others"]==0 else "keep" for v in d["abandon"]]}))

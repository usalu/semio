"""🐍️ Independent oracle of the edit health rules: which lane checks a path, how lane checks fold into the record of an origin, and which broken lanes defer a peer, derived with plain Python rules (no shared code) from the policy numbers and compared with the fixture."""
import json,os,sys
here=os.path.dirname(os.path.abspath(__file__))
fx=json.load(open(os.path.join(here,"🧫️fixtures","🔣️.json"),encoding="utf8"))
pol=json.load(open(os.path.join(here,"..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]
bad=[]
def lane_of(path):
    parts=path.split("/")
    if any(p in pol["excludedSegments"] for p in parts):return None
    name=parts[-1]
    for lane in sorted(pol["lanes"]):
        row=pol["lanes"][lane]
        if name in row["names"] or any(name.endswith(e) for e in row["extensions"]):return lane
    return None
for row in fx["routes"]:
    got=lane_of(row["path"])
    if got!=row["lane"]:bad.append(("route",row["path"],got))
stale=pol["staleMilliseconds"]
def fold(lanes,lane,outcome,agent,at):
    prev=next((l for l in lanes if l["lane"]==lane),None)
    kept=prev is not None and prev["status"]=="broken" and at-prev["atMs"]<=stale
    if outcome["status"]=="unchecked" and kept:new=dict(prev,reason=outcome.get("reason",""))
    elif outcome["status"]=="broken":
        new={"lane":lane,"status":"broken","atMs":at,"sinceMs":prev["sinceMs"] if kept else at,"agent":agent,"files":sorted(set(outcome["files"]))[:pol["maximumFiles"]],"diagnostics":outcome.get("diagnostics",[])[:pol["maximumDiagnostics"]],"reason":""}
    else:new={"lane":lane,"status":outcome["status"],"atMs":at,"sinceMs":at,"agent":agent,"files":[],"diagnostics":[],"reason":outcome.get("reason","") if outcome["status"]=="unchecked" else ""}
    return sorted([l for l in lanes if l["lane"]!=lane]+[new],key=lambda l:l["lane"])
for case in fx["folds"]:
    lanes=[];at=0
    for s in case["steps"]:
        at=s["atMs"];lanes=fold(lanes,s["lane"],s["outcome"],s["agent"],at)
    status="broken" if any(l["status"]=="broken" and at-l["atMs"]<=stale for l in lanes) else "unchecked" if any(l["status"]!="ok" for l in lanes) else "ok"
    got=[{"lane":l["lane"],"status":l["status"],"sinceMs":l["sinceMs"],"files":l["files"],"agent":l["agent"]} for l in lanes]
    if got!=case["lanes"] or status!=case.get("status",status):bad.append(("fold",case["id"],got,status))
for case in fx["deferrals"]:
    rows=[]
    for r in case["records"]:
        for l in r["lanes"]:
            if l["status"]=="broken" and case["nowMs"]-l["atMs"]<=stale:rows.append({"origin":r["origin"],"agent":l["agent"],"lane":l["lane"],"files":l["files"],"sinceMs":l["sinceMs"],"ageMs":case["nowMs"]-l["sinceMs"]})
    rows.sort(key=lambda r:(r["sinceMs"],r["origin"],r["lane"]))
    if rows!=case["rows"]:bad.append(("deferral",case["id"],rows))
for row in bad:print("MISMATCH",row)
print(len(fx["routes"]),"routes;",len(fx["folds"]),"folds;",len(fx["deferrals"]),"deferrals;",len(bad),"mismatches")
sys.exit(1 if bad else 0)

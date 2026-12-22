"""🐍️ Independent oracle of the pure healer rules: plays the language-agnostic fixture (plan, lease verdict, rendezvous assignment) with the standard library only and prints every mismatch; exit 1 on any.
@see ../🧫️fixtures/🔣️.json
"""
import hashlib,json,os,re,sys
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE=json.load(open(os.path.join(HERE,"..","🧫️fixtures","🔣️.json"),encoding="utf-8"))
POLICY=json.load(open(os.path.join(HERE,"..","..","🧬️schema","🔣️.json"),encoding="utf-8"))["definitions"]["Policy"]["const"]
MESH=json.load(open(os.path.join(HERE,"..","..","..","🕸️mesh","🧬️schema","🔣️.json"),encoding="utf-8"))["definitions"]["Policy"]["const"]
GIB=1073741824

def agent(comm,names): return comm in names

def start_hang(status):
    if not isinstance(status,dict) or not isinstance(status.get("boot"),dict) or not isinstance(status["boot"].get("state"),dict): return None
    phase=status["boot"]["state"].get("phase")
    return phase if phase in POLICY["startHangPhases"] else None

def plan(case):
    out=[];budget=POLICY["maximumPerHour"]-case["hourCount"];rule=POLICY["actions"]
    for t in case["targets"]:
        if budget<=0: break
        age=None if t["attest"] is None else t["attest"]["ageMs"]
        stalled=None if t["attest"] is None else t["attest"].get("stalledMs")
        minutes="unknown" if age is None else str(max(age,stalled or 0)//60000)
        act=t.get("activity");limit=rule["restart-replica"]["attestStaleMilliseconds"]
        alive=act is not None and act["ageMs"]<limit and act["stalledMs"]<limit
        cands=[]
        if not t["reachable"]:
            if t["macs"] and (age is None or age>=rule["wake"]["attestStaleMilliseconds"]): cands.append(("wake",list(t["macs"]),"heal.wake",{"peer":t["origin"],"minutes":minutes}))
        elif t["status"] is not None:
            s=t["status"]
            paused=[r for r in s["stopped"] if r["stoppedForMs"]>=MESH["resumeAfterSeconds"]*1000 and not r.get("heldByWarden")]
            if paused:
                names=[];[names.append(r["comm"]) for r in paused if r["comm"] not in names]
                cands.append(("resume-agents",[str(r["pid"]) for r in paused],"heal.resume-agents",{"peer":t["origin"],"count":str(len(paused)),"seconds":str(MESH["resumeAfterSeconds"]),"names":",".join(names)}))
            parents={}
            for z in s["zombies"]: parents[z["ppid"]]=parents.get(z["ppid"],0)+1
            if any(c>=rule["reap-zombies"]["minimum"] for c in parents.values()): cands.append(("reap-zombies",[],"heal.reap-zombies",{"peer":t["origin"],"count":str(len(s["zombies"]))}))
            if s.get("orphans",0)>=rule["end-orphans"]["minimum"]: cands.append(("end-orphans",[],"heal.end-orphans",{"peer":t["origin"],"count":str(s["orphans"])}))
            hung=start_hang(s) is not None
            b=s.get("boot",{}).get("facts",{}) if isinstance(s.get("boot"),dict) else {}
            h=(b.get("health") or {}).get("ageMs");wr=rule["restart-wedged"]
            if isinstance(s.get("replicaPid"),int) and s.get("boot") is None and (s.get("blocked") or {}).get("step")=="boot": h=wr["healthStaleMilliseconds"]
            if not hung and isinstance(s.get("replicaPid"),int) and isinstance(h,int) and h>=wr["healthStaleMilliseconds"] and not (isinstance((b.get("beat") or {}).get("ageMs"),int) and b["beat"]["ageMs"]<wr["healthStaleMilliseconds"]):
                last=case["history"].get(t["origin"]+"|restart-wedged")
                if last is not None and case["nowMs"]-last>=rule["rebaseline"]["settleMilliseconds"]: cands.append(("rebaseline",[],"heal.rebaseline",{"peer":t["origin"],"minutes":str(h//60000)}))
                cands.append(("restart-wedged",[],"heal.restart-wedged",{"peer":t["origin"],"minutes":str(h//60000)}))
            if not hung and not alive and (age is None or age>=rule["restart-replica"]["attestStaleMilliseconds"] or (stalled is not None and stalled>=rule["restart-replica"]["attestStaleMilliseconds"])): cands.append(("restart-replica",[],"heal.restart-replica",{"peer":t["origin"],"minutes":minutes}))
            p=case["pinned"];a=t["attest"];n=t["newerCode"];pb=case.get("pinnedBootVersion");ar=rule["adopt-code"]
            why=None
            if p is not None and a is not None and a["digest"]!=p:
                if a["digest"]=="": why="stuck"
                elif a.get("kind")=="native": why="boot" if ar["olderBootWithoutRecord"] and pb is not None and isinstance(s.get("bootVersion"),int) and s["bootVersion"]<pb else None
                elif n is not None: why="stuck" if n["state"] in ar["stuckStates"] and n["ageMs"]>=ar["stuckMilliseconds"] else None
                elif ar["olderBootWithoutRecord"] and pb is not None and isinstance(s.get("bootVersion"),int) and s["bootVersion"]<pb: why="boot"
            if alive: why=None
            if why=="boot": cands.append(("adopt-code",[p],"heal.adopt-boot",{"peer":t["origin"],"running":str(s["bootVersion"]),"pinned":str(pb)}))
            elif why=="stuck": cands.append(("adopt-code",[p],"heal.adopt-code",{"peer":t["origin"],"running":"none" if a["digest"]=="" else a["digest"][:12],"pinned":p[:12]}))
            if s["diskFreeBytes"] is not None and s["diskFreeBytes"]<rule["collect-disk"]["floorBytes"]: cands.append(("collect-disk",[],"heal.collect-disk",{"peer":t["origin"],"free":str(s["diskFreeBytes"]//GIB),"floor":str(rule["collect-disk"]["floorBytes"]//GIB)}))
        esc=rule["escalate"]["attestStaleMilliseconds"]
        if not alive and start_hang(t["status"]) is None and (age is None or age>=esc or (stalled is not None and stalled>=esc)):
            tried=sorted({k.split("|",1)[1] for k in case["history"] if k.startswith(t["origin"]+"|") and k.split("|",1)[1]!="escalate"})
            cands.append(("escalate",[],"heal.escalate",{"peer":t["origin"],"minutes":minutes,"actions":",".join(tried) if tried else "none"}))
        for action,args,key,params in cands:
            last=case["history"].get(t["origin"]+"|"+action)
            if rule[action]["enabled"] and (last is None or case["nowMs"]-last>=rule[action]["cooldownMilliseconds"]):
                out.append({"peer":t["origin"],"action":action,"args":args,"reason":{"key":key,"params":params}});budget-=1;break
    return out

def lease(case):
    l=case["lease"]
    return "acquire" if l is None or l["untilMs"]<=case["nowMs"] else "renew" if l["holder"]==case["self"] else "held"

def assign(case): return [h for _,h in sorted((hashlib.sha256((case["target"]+"|"+h).encode()).hexdigest(),h) for h in case["healers"] if h!=case["target"])][:case["count"]]

def shape_refused(case):
    o,r=case["order"],case["outcome"]
    return o is not None and r is not None and isinstance(o.get("mode"),str) and r.get("state")=="refused" and r.get("reason")=="shape" and "sequence" in o and r.get("sequence")==o["sequence"]

def direct_mode(case):
    rule=POLICY["actions"]["direct-restart"];age=case["ageMs"]
    behind=not case["shapeRefused"] and case["pinned"] is not None and case["digest"] is not None and case["digest"]!=case["pinned"]
    if behind and age is not None and age>=rule["adoptStoreAfterMilliseconds"]: return "adopt-store"
    return "rebaseline" if age is None or age>=rule["rebaselineAfterMilliseconds"] else "restart"

failures=[]
for case in FIXTURE["shapeRefused"]:
    if shape_refused(case)!=case["expected"]: failures.append("shapeRefused: "+case["name"])
for case in FIXTURE["directMode"]:
    if direct_mode(case)!=case["expected"]: failures.append("directMode: "+case["name"])
for case in FIXTURE["plan"]:
    if plan(case)!=case["expected"]: failures.append("plan: "+case["name"]+": "+json.dumps(plan(case)))
for case in FIXTURE["lease"]:
    if lease(case)!=case["expected"]: failures.append("lease: "+json.dumps(case))
for case in FIXTURE["assign"]:
    if assign(case)!=case["expected"]: failures.append("assign: "+case["target"])
for line in failures: print(line)
sys.exit(1 if failures else 0)

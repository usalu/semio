"""🧮️ Decides, without writing anything, what happens to the open blockers the readiness loop filed: resolve, defer, duplicate or keep, each with its evidence. Output: 🗑️generated/plan.json."""
import json,re,time,os,collections
H=os.path.dirname(os.path.abspath(__file__)); S="/Users/Shared/semio-store/v1/origins"; now=time.time()*1000; day=864e5
rd=lambda p:json.load(open(p))
R=rd(f"{H}/🗑️generated/open.json"); R=R.get("blockers",R)
utc=lambda ms:time.strftime("%Y-%m-%d %H:%M UTC",time.gmtime(ms/1000))
ready={}; runs={}
for o in os.listdir(S):
    try: ready[o]=rd(f"{S}/{o}/ready.json")
    except Exception: continue
    try: runs[o]=rd(f"{S}/{o}/ready-timings.json").get("runs") or []
    except Exception: runs[o]=[]
fresh=lambda o:o in ready and now-ready[o]["updatedMs"]<36e5
live=lambda o:fresh(o) and not ready[o].get("fallback")
STAGE=re.compile(r"Stage ([\w-]+) (?:/|failed|ended)|ready-log-([\w-]+?)-failed")
IMPORT=re.compile(r"does not import|Export named '|Cannot find module '\.")
HELD={"native","repo-mcp","worker-status","fleet-host"}; NOTICE="The graph used a planning snapshot"
plan=[]
for r in R:
    if "fleet-readiness" not in r["reporters"]: continue
    s={a or b for a,b in STAGE.findall(" ".join([r.get("detail") or ""]+[str(e) for e in r.get("evidence") or []]))}; O=r["origins"]; last=r["lastAt"]; v=("keep","","")
    if NOTICE in r["summary"]: v=("duplicate","","The summary quotes the planning-snapshot notice, which is information printed last, not the cause; the cause rules of ready-true-cause-stage name the line above it.")
    elif now-last<2*day: v=("keep","","seen within 48 h")
    elif IMPORT.search(r["summary"]) and not s-{"native"}:
        good=[o for o in O if live(o)]
        if good: v=("resolve","",f"The readiness role of {', '.join(sorted(good))} runs from the live tree today (records of the last hour, no sealed fallback), so its whole import tree loads. Last seen {utc(last)}. A return files a new blocker.")
    elif s and s<=HELD: v=("deferred","",f"Stage {', '.join(sorted(s))} has not run since the hold of 22 December (or waits for a CLI release), so this can be neither confirmed nor refuted. Last seen {utc(last)}. A return adds a confirmation here, so check this list when the hold is released.")
    elif len(s)==1:
        g=next(iter(s)); at={o:max([x["endedMs"] for x in runs.get(o,[]) if x["stage"]==g and x["outcome"]=="ok" and x["endedMs"]>last],default=0) for o in O if fresh(o)}
        if at and all(at.values()): v=("resolve","",f"Stage {g} completed after the fault on every reporting worker that is alive: {', '.join(f'{o} {utc(t)}' for o,t in sorted(at.items()))}. Last seen {utc(last)}.")
    plan.append(dict(id=r["id"],stage=sorted(s),origins=O,last=utc(last),confirmations=r["confirmations"],score=r["score"],summary=r["summary"],decision=v[0],note=v[2]))
json.dump(plan,open(f"{H}/🗑️generated/plan.json","w"),ensure_ascii=False,indent=1)
print(collections.Counter(p["decision"] for p in plan))
for d in("resolve","deferred","duplicate","keep"):
    P=sorted([p for p in plan if p["decision"]==d],key=lambda p:-p["score"]); print("==",d,len(P),collections.Counter(tuple(p["stage"]) for p in P).most_common(8))
    for p in P[:9 if d!="keep" else 40]: print("  ",p["id"],round(p["score"]),p["stage"],p["last"][5:16],len(p["origins"]),p["summary"][:130])

#!/usr/bin/env python3
"""🚪 Independent model of one install owner per role: the loop runs one stage at a time; a claim of the heal watcher (taken while the worker is ready, no stage is in flight, no failure is recorded and nothing fits) makes every run of the installing stage the heal run, a turn with nothing to do runs or adopts it, its terminal end writes the one outcome, a stall restart or a detached run keeps the claim, and a role starts by ending an open claim of its origin that no flight names. Arguments: the scenarios. Prints one JSON document of traces."""
import json,sys
cases=json.load(open(sys.argv[1],encoding="utf8"))["scenarios"]
def simulate(case):
    claims={};flight=None;inflight=False;current=case["start"]["current"];ready=True;failure=False;compatible=False
    runs=[];stops=0;claimed=False;ready_heal=True;heal_seen=False
    if case["start"]["orphan"]:claims[1]=None
    for role in case["roles"]:
        queue=list(role["runs"])
        if flight is None:
            for n,state in claims.items():
                if state is None:claims[n]="cancelled"
        turns=0
        while turns<50:
            turns+=1
            heal=flight is not None
            if inflight or not current or heal:
                if not queue:break
                kind=queue.pop(0);runs.append({"stage":"repo-mcp","heal":heal})
                if heal:heal_seen=True;ready_heal=ready_heal and current
                if kind=="detach":inflight=True;break
                inflight=False
                if kind=="stall":
                    if claimed:stops+=1
                    if flight is None and ready and not failure and not compatible:
                        n=max(claims,default=0)+1;claims[n]=None;flight=n;claimed=True
                    continue
                if kind=="publish":compatible=True;current=True
                if kind=="fail":failure=True
                if heal:claims[flight]="published" if kind=="publish" else "failed";flight=None
                continue
            if flight is None and ready and not failure and not compatible:
                n=max(claims,default=0)+1;claims[n]=None;flight=n;claimed=True;continue
            break
    return {"runs":runs,"outcomes":[{"number":n,"state":s} for n,s in sorted(claims.items()) if s is not None],"stopsAfterClaim":stops,"maxInstalls":1,"readyDuringHeal":heal_seen and ready_heal,"flightLeft":flight is not None}
print(json.dumps([simulate(c) for c in cases],ensure_ascii=False))

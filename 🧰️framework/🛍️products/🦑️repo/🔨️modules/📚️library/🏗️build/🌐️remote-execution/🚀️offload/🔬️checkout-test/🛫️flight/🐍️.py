"""🛫️ Independent model of the single flight: replays the events of every vector over one running and one waiting run and answers what was proven, promoted, served to each caller, announced and observed.
@see ./🟦️.ts
@see ./🧪️vectors.json
"""
import json,sys

def cursors(cut):
    try:
        value=json.loads(cut)
    except ValueError:
        return None
    return value if isinstance(value,dict) else None

def covers(waiting,asked):
    have,need=cursors(waiting),cursors(asked)
    if have is None or need is None:
        return False
    return all(origin in have and (have[origin]["segment"],have[origin]["bytes"])>=(wanted["segment"],wanted["bytes"]) for origin,wanted in need.items())

def case(row):
    state={"settled":None,"failed":None,"running":None,"queued":None,"proofs":0,"promotions":0}
    served,ends={},[]
    def start(run):
        state["running"]=run
        state["proofs"]+=1
    def end(ready,number):
        run=state["running"]
        cancelled=not run["callers"]
        if ready:
            state["settled"],state["failed"]=None if run["cut"]=="none" else run["cut"],None
        elif not cancelled:
            state["failed"]=run["cut"]
            if state["settled"]==run["cut"]:
                state["settled"]=None
        for caller in run["callers"]:
            served[str(caller)]=("ready@" if ready else "failed@")+str(number)
        state["running"]=None
        waiting,state["queued"]=state["queued"],None
        if waiting:
            start(waiting)
        elif not cancelled:
            ends.append(run["cut"]+(":ready" if ready else ":failed"))
    for number,event in enumerate(row["events"]):
        running,queued=state["running"],state["queued"]
        if "ask" in event:
            cut=event["ask"]
            if not event.get("fresh") and running and running["callers"] and running["cut"]==cut:
                running["callers"].append(number)
            elif not running:
                start({"cut":cut,"callers":[number]})
            else:
                queued=queued or {"cut":cut,"callers":[]}
                if not covers(queued["cut"],cut):
                    queued["cut"]=cut
                queued["callers"].append(number)
                state["queued"]=queued
        elif "cancel" in event:
            served[str(event["cancel"])]="cancelled@"+str(number)
            for name in ("running","queued"):
                run=state[name]
                if run and event["cancel"] in run["callers"]:
                    run["callers"].remove(event["cancel"])
                    if name=="queued" and not run["callers"]:
                        state["queued"]=None
        elif "proof" in event:
            if event["proof"] and running["callers"]:
                end(True,number)
            elif not running["callers"]:
                end(False,number)
            else:
                state["promotions"]+=1
        else:
            end(event["promotion"],number)
    def observe(cut):
        running,queued=state["running"],state["queued"]
        if state["settled"]==cut:
            return "sealed"
        if running and running["callers"] and running["cut"]==cut or queued and queued["cut"]==cut:
            return "promoting"
        return "failed" if state["failed"]==cut else "none"
    return {"proofs":state["proofs"],"promotions":state["promotions"],"served":served,"ends":ends,"observe":{cut:observe(cut) for cut in row["want"]["observe"]}}

print(json.dumps([case(row) for row in json.load(open(sys.argv[1],encoding="utf-8"))["cases"]]))

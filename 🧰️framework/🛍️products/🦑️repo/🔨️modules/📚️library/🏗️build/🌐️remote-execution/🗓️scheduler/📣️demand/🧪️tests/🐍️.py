"""🐍️ Independent Python oracle of the scheduler demand: what wants one worker (queued operations it may take, operations pinned to it, declined operations within the window) and the ledger of declined operations (one entry per requester and operation, renewed by a repeat, dropped outside the window, bounded, settled by a queued operation of the requester). Reads the vectors on stdin and prints the judgments."""
import json,sys

def counts(origin,now,window,declined,queued):
    q=p=d=0
    for row in queued:
        if row.get("requester")==origin:continue
        if "pin" in row:
            if row["pin"]==origin:p+=1
            continue
        if origin in row["eligible"]:q+=1
    for row in declined:
        age=now-row["atMs"]
        if age<0 or age>window or row["requester"]==origin:continue
        if "pin" in row:
            if row["pin"]==origin:p+=1
            continue
        d+=1
    return {"queued":q,"pinned":p,"declined":d}

def ledger(case,window):
    rows={}
    for step in case["steps"]:
        kind=step[0]
        if kind=="record":
            key=step[1]+"|"+step[2]
            rows.pop(key,None)
            rows[key]={"requester":step[1],"atMs":step[3],"pin":step[4] if len(step)>4 else None}
            while len(rows)>case["maximum"]:rows.pop(next(iter(rows)))
        elif kind=="settle":
            pin=step[2] if len(step)>2 else None
            for key in [k for k,v in rows.items() if v["requester"]==step[1] and v["pin"]==pin]:rows.pop(key)
        elif kind=="live":
            now=step[1]
            for key in [k for k,v in rows.items() if now-v["atMs"]>window or now-v["atMs"]<0]:rows.pop(key)
            out=[[k,v["atMs"]] for k,v in rows.items()]
    return out

v=json.load(sys.stdin)
print(json.dumps({"counts":[counts(c["origin"],v["nowMs"],v["windowMilliseconds"],c["declined"],c["queued"]) for c in v["cases"]],"ledger":[ledger(c,v["windowMilliseconds"]) for c in v["ledger"]]}))

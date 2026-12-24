import json,sys
here=sys.argv[1]
policy=json.load(open(here+"/../🧬️schema/🔣️.json",encoding="utf8"))["definitions"]["Policy"]["const"]
vectors=json.load(open(here+"/🧫️vectors.json",encoding="utf8"))
def positive(value): return type(value) is int and value>0
def publication(text,at=None,before=None):
    at=vectors["nowMs"] if at is None else at
    try: held=json.loads(text)
    except ValueError: return None
    if held.get("version")!=1 or not positive(held.get("count")): return None
    reasons={name:held.get("reasons",{}).get(name) for name in policy["reasons"]}
    return {"version":1,"atMs":at,"sinceMs":before["sinceMs"] if before else at,"passes":before["passes"]+1 if before else 1,"count":held["count"],"reasons":{k:v for k,v in reasons.items() if positive(v)},"paths":[p for p in held.get("paths",[]) if isinstance(p,str)][:policy["maximumPaths"]]}
run=[];before=None
for at in vectors["passes"]["atMs"]:
    before=publication(vectors["passes"]["text"],at,before);run.append([before,before["passes"]>policy["findingAfterPasses"]])
def warm(i):
    w=policy["warm"];last=i.get("last")
    stuck=last is not None and "heldAfter" in last and last["heldAfter"]>=last["heldBefore"]>0
    pause=min(last["pauseMs"]*2,w["maximumPauseMilliseconds"]) if stuck else w["everyMilliseconds"]
    wanted=last is None or (i["held"]>0 and "heldAfter" in last and i["nowMs"]-last["atMs"]>=pause)
    free=i["availableMegabytes"]
    return {"run":wanted and (free is None or free>=w["floorMegabytes"]),"pauseMs":pause}
print(json.dumps({"warm":[warm(c["input"]) for c in vectors["warm"]],"cases":[publication(case["text"]) for case in vectors["cases"]],"run":run}))

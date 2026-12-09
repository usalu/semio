import json,math,sys

def lost(case):
    age,owner,timeout,live,grace=case["age"],case["owner"],case["timeout"],case["live"],case["grace"]
    if case.get("awake") is not None:
        age=min(age,case["awake"])
    if owner=="queued":
        return False
    if owner=="gone":
        return age>=grace
    if owner=="stopped":
        return age>=max(timeout,case.get("stopped",3600000))
    if owner=="alive":
        cap=max(timeout,live)
        load=case["load"]
        bound=cap if load is None else min(cap,timeout*(1+2*math.ceil(max(0.0,load))))
        return age>=bound
    return age>=timeout

def bound(case):
    cap=max(case["timeout"],case["live"])
    load=case["load"]
    return cap if load is None else min(cap,case["timeout"]*(1+2*math.ceil(max(0.0,load))))

cases=json.load(sys.stdin)["cases"]
print(json.dumps([{"lost":lost(c),"bound":bound(c)} for c in cases]))

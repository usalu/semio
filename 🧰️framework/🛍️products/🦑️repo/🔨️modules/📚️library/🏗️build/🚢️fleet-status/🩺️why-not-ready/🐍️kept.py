import json,math,sys
policy=json.load(open(sys.argv[1],encoding="utf8"))["policy"]["scheduler"];cases=json.load(open(sys.argv[2],encoding="utf8"))
def kept(v):
    k,a=v["kept"],v["agent"]
    if k is None or a is None or v["origin"] not in k["registered"]:return False
    age=v["nowMs"]-k["atMs"]
    if age<0 or age>policy["keptLeaseMilliseconds"]:return False
    if not a["running"] or a["startedMs"] is None or a["startedMs"]>k["atMs"] or a["recordMs"] is None:return False
    record=v["nowMs"]-a["recordMs"]
    return 0<=record<=policy["agentRecordMaximumAgeMilliseconds"]
def deadline(v):
    load=v["loadPerCore"]
    load=1 if load is None or not math.isfinite(load) else max(1,load)
    return min(policy["deadlineMaximumMilliseconds"],math.ceil(policy["deadlineBaseMilliseconds"]*load*(v["attempt"]+1)))
print(json.dumps({"kept":[kept(v) for v in cases["schedulerKept"]],"deadlines":[deadline(v) for v in cases["schedulerDeadlines"]]}))

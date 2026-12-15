import json,sys
v=json.load(open(sys.argv[1]))
aged=v["agedAfterMilliseconds"]
def order(case):
    now=case["nowMs"]
    def key(w):
        first=w.get("firstAskedMs")
        old=first is not None and now-first>=aged
        return (0,first,w["arrival"]) if old else (1,-w["remainingMs"],-w["predictedBytes"],w["arrival"])
    return [w["id"] for w in sorted(case["waiters"],key=key)]
def budget(case):
    progressed=case["started"]>case["startedBefore"] and case["started"]>1
    return case["nowMs"] if progressed else case["beganMs"]
print(json.dumps({"order":{c["name"]:order(c) for c in v["order"]},"budget":{c["name"]:budget(c) for c in v["budget"]}}))

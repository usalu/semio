import json,sys
"""Independent oracle for the collector lock holder state and beat: reads the case file and prints one JSON row per case."""
cases=json.load(open(sys.argv[1]))
def holder(c):
    if not c["known"]:
        return ("unnamed-fresh",False) if c["beatAgeMilliseconds"]<c["staleMilliseconds"] else ("unnamed-stale",True)
    if not c["alive"]:return ("dead",True)
    idle="progressAgeMilliseconds" in c and c["progressAgeMilliseconds"]>=c["progressStaleMilliseconds"]
    return ("stalled",True) if c["beatAgeMilliseconds"]>=c["staleMilliseconds"] or idle else ("live",False)
def beat(c):
    return c["progress"]!=c["last"] or c["atMilliseconds"]<c["lastAtMilliseconds"] or c["atMilliseconds"]-c["lastAtMilliseconds"]>=c["everyMilliseconds"]
out={"holder":[list(holder(c)) for c in cases["holder"]],"beat":[beat(c) for c in cases["beat"]],"every":[max(1,c["stale"]//4) for c in cases["every"]]}
print(json.dumps(out))

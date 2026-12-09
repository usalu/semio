import json,sys
rules=json.load(open(sys.argv[1]))
patterns=rules["patterns"]
def stale(stage,lines):
    return stage not in("native","tools") and any(p in l for l in lines for p in patterns)
def delay(count):
    r=rules["resend"]
    return min(r["maximumMilliseconds"],r["baseMilliseconds"]*r["factor"]**max(0,count-1))
def already(ids,sent,now):
    if sent is None:return False
    return "repo" not in ids or now-sent["atMs"]<delay(sent["count"])
def pending(refusal,native,failure):
    if refusal is None or not any(p in refusal["message"] for p in patterns):return False
    return refusal["atMs"]>(native if native is not None else float("-inf")) and refusal["atMs"]>(failure if failure is not None else float("-inf"))
print(json.dumps({
 "stale":[stale(r["stage"],r["lines"]) for r in rules["stale"]],
 "delays":[delay(r["count"]) for r in rules["resend"]["delays"]],
 "sent":[already(r["ids"],r["sent"],r["now"]) for r in rules["sent"]],
 "pending":[pending(r["refusal"],r["nativeDoneMs"],r["failureAtMs"]) for r in rules["pending"]]}))

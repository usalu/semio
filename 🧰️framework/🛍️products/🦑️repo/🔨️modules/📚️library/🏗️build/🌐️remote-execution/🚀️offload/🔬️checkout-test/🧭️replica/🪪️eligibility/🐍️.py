import json,sys
rules=json.load(open(sys.argv[1]))
maximum=rules["maximumPollAgeSeconds"]
def decide(case):
    record,poll,expect=case.get("record"),case.get("poll"),case["expect"]
    if record is not None and record.get("refusal") in rules["blockingRefusals"]:return ("launcher-refused",False)
    if record is not None and record["liveness"]=="ready":return ("record",True)
    if poll is None:return ("no-evidence" if record is None else "record-stale",False)
    if poll["ageSeconds"]>maximum:return ("poll-stale",False)
    if poll["code"] is None or expect["code"] is None or poll["platform"] is None or expect["platform"] is None:return ("code-unknown",False)
    if poll["code"]!=expect["code"]:return ("code-differs",False)
    if poll["platform"]!=expect["platform"]:return ("platform-differs",False)
    return ("poll",True)
cases=json.load(sys.stdin)
print(json.dumps([{"reason":r,"eligible":e} for r,e in map(decide,cases)]))

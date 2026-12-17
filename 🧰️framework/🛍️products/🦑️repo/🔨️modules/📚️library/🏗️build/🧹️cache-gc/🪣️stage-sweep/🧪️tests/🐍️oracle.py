import json,sys

def decide(fixture,case):
    budget=max(0,case["areaBudgetBytes"]-case["otherBytes"])
    total=sum(row["bytes"] for row in case["stages"])
    def block(row):
        if row["lockHeld"]:return "held:stage-lock"
        if row["ownerAlive"]:return "held:session"
        if row["ageMs"]<fixture["quietMs"]:return "quiet"
        return None
    evicted=[];kept={}
    for row in sorted(case["stages"],key=lambda row:row["name"]):
        if row["ageMs"]>=fixture["unusedAgeMs"]:
            reason=block(row)
            if reason:kept[row["name"]]=reason
            else:evicted.append(row["name"])
    remaining=total-sum(row["bytes"] for row in case["stages"] if row["name"] in evicted)
    if remaining>budget:
        for row in sorted([row for row in case["stages"] if row["name"] not in evicted],key=lambda row:(-row["ageMs"],row["name"])):
            if remaining<=budget:break
            reason=block(row)
            if reason:kept[row["name"]]=reason;continue
            evicted.append(row["name"]);remaining-=row["bytes"]
    return {"id":case["id"],"evicted":sorted(evicted),"kept":{name:reason for name,reason in kept.items() if name not in evicted}}

fixture=json.load(open(sys.argv[1],encoding="utf8"))
print(json.dumps([decide(fixture,case) for case in fixture["cases"]]))

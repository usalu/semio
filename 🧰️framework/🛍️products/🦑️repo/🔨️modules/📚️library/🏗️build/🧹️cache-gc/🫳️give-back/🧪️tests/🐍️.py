"""🐍️ Independent oracle for the choice of the image that gives its freed blocks back."""
import json,sys
data=json.load(sys.stdin)
rule=data["rule"]


def verdict(row):
    facts=row.get("facts")
    if not facts or not facts["mounted"]:
        return "unmounted"
    inside=facts.get("inside")
    if not inside:
        return "unmeasured"
    tight=inside["hostFreeBytes"]<rule["reclaimTightHostFreeBytes"]
    floor=rule["reclaimFloorBytes"]//8 if tight else rule["reclaimFloorBytes"]
    slack=facts["allocatedBytes"]-inside["usedBytes"]
    if slack<floor or not (tight or facts["allocatedBytes"]*100>=inside["usedBytes"]*rule["reclaimRatioPercent"]):
        return "nothing"
    if slack*100<facts["allocatedBytes"]*rule["minimumSlackPercent"]:
        return "small"
    if inside["hostFreeBytes"]<rule["minimumHostFreeBytes"]:
        return "host-low"
    if inside["capacityBytes"]>rule["maximumContainerBytes"]:
        return "oversize"
    if inside["capacityBytes"]-inside["usedBytes"]<rule["minimumInsideFreeBytes"]:
        return "full"
    return "backed-off" if row["backedOff"] else "due"


def kick(row):
    if not row["effective"]:
        return "ineffective"
    slack=max(0,row["beforeBytes"]-row["usedBytes"])
    return "meagre" if row["givenBytes"]*100<slack*rule["meagreReturnPercent"] else "reset"


def choice(rows):
    found=[(row["facts"]["inside"]["usedBytes"]-row["facts"]["allocatedBytes"],row["partition"]) for row in rows if verdict(row)=="due"]
    return min(found)[1] if found else None


if sys.argv[1:]==["kicks"]:
    print(json.dumps([kick(row) for row in data["kicks"]]))
    sys.exit()
print(json.dumps([{"choice":choice(case["rows"]),"verdicts":[verdict(row) for row in case["rows"]]} for case in data["cases"]]))

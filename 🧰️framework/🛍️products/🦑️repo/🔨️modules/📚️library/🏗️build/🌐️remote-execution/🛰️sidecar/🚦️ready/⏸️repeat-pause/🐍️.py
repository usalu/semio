"""⏸️ Independent model of the repeat pause: replays the vectors and prints, per case, the count, the time of the next attempt and what ends the pause.
Usage: 🐍️.py <schema> <vectors>
@see ./🧪️vectors.json
"""
import json,sys
POLICY=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["Policy"]["const"]
VECTORS=json.load(open(sys.argv[2],encoding="utf-8"))

def pause(count):
    wait=POLICY["baseMilliseconds"]
    for _ in range(POLICY["pauseFrom"],count+1):
        wait=min(wait*2,POLICY["ceilingMilliseconds"])
    return wait if count>=POLICY["pauseFrom"] else 0

def counted(row):
    previous,upcoming=row["previous"],row["next"]
    if upcoming["code"]!=POLICY["code"]:
        return {"count":None,"nextAttemptMs":upcoming["nextAttemptMs"],"waiting":False}
    key=lambda failure,summary:(failure["code"],failure["stage"],failure.get("stageDigest"),summary)
    same=previous is not None and "stageDigest" in upcoming and key(previous,previous.get("repeat",{}).get("summary",row.get("previousSummary")))==key(upcoming,row["summary"])
    count=previous.get("repeat",{}).get("count",1)+1 if same else 1
    changed=any(entry["stamp"] is not None and entry["stamp"]["modifiedMs"]>=row["startedMs"] for entry in row["watched"])
    until=upcoming["atMs"]+(pause(count) if row["pausable"] and not changed else 0)
    absent=any(entry["stamp"] is None for entry in row["watched"])
    return {"count":count,"nextAttemptMs":max(until,upcoming["nextAttemptMs"]),"waiting":row["pausable"] and (absent or until>upcoming["nextAttemptMs"])}

def woken(row):
    repeat=row["repeat"]
    if any(entry["stamp"] is None and row["stamps"].get(entry["file"]) is not None for entry in repeat["watched"]):
        return "arrived"
    if "implementation" in repeat and row["implementation"] is not None and repeat["implementation"]!=row["implementation"]:
        return "implementation"
    return "file" if any(row["stamps"].get(entry["file"])!=entry["stamp"] for entry in repeat["watched"]) else None

print(json.dumps({"pause":[pause(row["count"]) for row in VECTORS["pause"]],"failure":[counted(row) for row in VECTORS["failure"]],"wake":[woken(row) for row in VECTORS["wake"]]}))

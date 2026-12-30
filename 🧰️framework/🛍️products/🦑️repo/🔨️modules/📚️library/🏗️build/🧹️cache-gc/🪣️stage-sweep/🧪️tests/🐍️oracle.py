import json,re,sys

OVERLAY=re.compile(r"st-[A-Za-z0-9._-]+-[0-9a-f]{6}")
SIDE=(".lock",".sync.json",".real")

def overlay(name):
    return OVERLAY.fullmatch(name) is not None and not name.endswith(SIDE)

def kind(policy,name):
    if overlay(name):return "overlay"
    own=re.escape(policy["trashPrefix"])+"[0-9a-f]{%d}"%policy["trashCharacters"]
    if re.fullmatch(own,name) or re.fullmatch(policy["slotTrash"],name):return "trash"
    return "unknown" if name.startswith(policy["unknownPrefix"]) else "ignored"

def standing(policy,row):
    base=row.get("base")
    if base is None or base["size"]!=row["size"]:return "foreign"
    proven="at" in row and row["ctimeMs"]-row["at"]<=policy["untouchedToleranceMs"] and abs(base["mtimeMs"]-row["mtimeMs"])<policy["equalTimeToleranceMs"]
    return "untouched" if proven else "compare"

def emergency(policy,case):
    stages=[row for row in case["stages"] if overlay(row["name"])]
    newest=[row["name"] for row in sorted(stages,key=lambda row:(row["ageMs"],row["name"]))[:case["recent"]]]
    kept={}
    for row in stages:
        for reason,true in (("lock",row["lockHeld"]),("session",row["ownerAlive"]),("mount",row["mounted"]),("quiet",row["ageMs"]<policy["quietMs"]),("recent",row["name"] in newest)):
            if true:
                kept[row["name"]]=reason
                break
    trash=sorted(name for name in case["trash"] if kind(policy,name)=="trash")
    free=sorted((row for row in stages if row["name"] not in kept),key=lambda row:(row["stageExists"],-row["ageMs"],row["name"]))
    return {"id":case["id"],"order":trash+[row["name"] for row in free],"kept":kept}

schema=json.load(open(sys.argv[1],encoding="utf8"))
fixture=json.load(open(sys.argv[2],encoding="utf8"))
policy=schema["definitions"]["Policy"]["const"]
print(json.dumps({"entries":[{"entry":row["entry"],"kind":kind(policy,row["entry"])} for row in fixture["entries"]],"emergency":[emergency(policy,case) for case in fixture["emergency"]],"standing":[standing(policy,row) for row in fixture["standing"]]}))

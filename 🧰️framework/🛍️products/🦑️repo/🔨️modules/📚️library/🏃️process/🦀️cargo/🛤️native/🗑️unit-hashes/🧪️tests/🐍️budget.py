import json,sys

def plan(case):
    pool=[unit for unit in case["units"] if not unit["leased"] and case["nowMs"]-unit["usedMs"]>=case["minimumAgeMs"]]
    pool.sort(key=lambda unit:(unit["newest"],unit["usedMs"],unit["path"]))
    out,total=[],0
    for unit in pool:
        if total>=case["needBytes"]:
            break
        total+=unit["bytes"]
        out.append(unit["path"])
    return out

print(json.dumps([plan(case) for case in json.load(sys.stdin)]))

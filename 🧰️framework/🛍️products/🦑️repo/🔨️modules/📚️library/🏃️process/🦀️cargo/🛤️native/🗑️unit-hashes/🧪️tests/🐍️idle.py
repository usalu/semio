import json,sys

def sessions(case):
    rows=case["sessions"]
    if not rows:
        return []
    newest=max(rows,key=lambda row:(row["usedMs"],row["name"]))
    gone=[row for row in rows if row["name"]!=newest["name"] and not row["held"] and case["nowMs"]-row["usedMs"]>=case["idleMs"]]
    return [row["name"] for row in sorted(gone,key=lambda row:(row["usedMs"],row["name"]))]

def lanes(case):
    gone=[row for row in case["lanes"] if not row["claimed"] and not row["held"] and case["nowMs"]-row["lastUsedMs"]>=case["idleMs"]]
    return [row["id"] for row in sorted(gone,key=lambda row:(row["lastUsedMs"],row["id"]))]

data=json.load(sys.stdin)
print(json.dumps({"sessions":[sessions(case) for case in data["sessions"]],"lanes":[lanes(case) for case in data["lanes"]]}))

import json,sys

def plan(case):
    units=case["units"]
    now,guard,start=case["nowMs"],case["ageGuardMs"],case["buildStartMs"]
    valid=[unit for unit in units if unit["valid"]]
    def rank(unit):
        return (-unit["usedMs"],unit["path"])
    top={}
    for unit in sorted(valid,key=rank):
        top.setdefault((unit["crate"],unit["kind"]),unit["path"])
    why={}
    for unit in units:
        if unit["leased"]:
            why[unit["path"]]="leased"
        elif now-unit["usedMs"]<guard:
            why[unit["path"]]="recent"
        elif unit["valid"] and start is not None and unit["usedMs"]>=start:
            why[unit["path"]]="latest-plan"
        elif unit["valid"] and top[(unit["crate"],unit["kind"])]==unit["path"]:
            why[unit["path"]]="newest"
    builders={}
    for unit in valid:
        if unit["fingerprint"]:
            builders.setdefault(unit["fingerprint"],[]).append(unit)
    changed=True
    while changed:
        changed=False
        for unit in valid:
            if unit["path"] not in why:
                continue
            for dependency in unit["deps"]:
                for made in builders.get(dependency,[]):
                    if made["path"] not in why:
                        why[made["path"]]="dependency"
                        changed=True
    keep=sorted(({"path":path,"why":reason} for path,reason in why.items()),key=lambda row:row["path"])
    gone=sorted((unit for unit in units if unit["path"] not in why),key=lambda unit:(unit["usedMs"],unit["path"]))
    return {"keep":keep,"remove":[{"path":unit["path"],"reason":"superseded" if unit["valid"] else "orphan"} for unit in gone]}

print(json.dumps([plan(case) for case in json.load(sys.stdin)]))

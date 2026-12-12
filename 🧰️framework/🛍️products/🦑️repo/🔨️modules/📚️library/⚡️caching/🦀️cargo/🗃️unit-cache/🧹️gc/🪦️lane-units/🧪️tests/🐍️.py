import json,sys

policy=json.load(open(sys.argv[1],encoding="utf8"))["definitions"]["Policy"]["const"]["laneUnits"]

def fill(used,capacity):
    return min(100,used*100//capacity) if capacity>0 else 0

def plan(state):
    percent=fill(state["usedBytes"],state["capacityBytes"])
    builds=sorted(state["builds"],reverse=True)
    if percent<policy["fillPercent"]:
        return {"kind":"below","fillPercent":percent,"builds":len(builds),"superseded":[]}
    pressure=percent>=policy["pressureFillPercent"]
    reference=min(policy["referenceBuilds"],len(builds)) if pressure else policy["referenceBuilds"]
    if len(builds)<max(1,reference):
        return {"kind":"no-evidence","fillPercent":percent,"builds":len(builds),"superseded":[]}
    since=builds[reference-1]
    def referenced(unit):
        return unit["lastUsedMs"]>=since or state["nowMs"]-unit["lastUsedMs"]<policy["graceMilliseconds"]
    replaced={(unit["crate"],unit["kind"]) for unit in state["units"] if referenced(unit)}
    gone=[unit for unit in state["units"] if not referenced(unit) and (pressure or (unit["crate"],unit["kind"]) in replaced)]
    gone.sort(key=lambda unit:(unit["lastUsedMs"],unit["path"]))
    paths=[unit["path"] for unit in gone]
    answer={"kind":"plan" if paths else "clean","fillPercent":percent,"builds":len(builds),"superseded":paths}
    if pressure:
        answer["pressure"]=True
    return answer

def counted(row):
    skipped=set(row["interruptedMs"])
    return sorted((value for value in row["startedMs"] if value not in skipped),reverse=True)

if len(sys.argv)>2 and sys.argv[2]=="counted":
    print(json.dumps([counted(row) for row in json.load(sys.stdin)]))
else:
    print(json.dumps([plan(state) for state in json.load(sys.stdin)]))

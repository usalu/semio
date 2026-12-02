import json,sys

def host_floor(m,total):
    return min(m["hostFreeFloorBytes"],max(m["alignBytes"],(total*m["hostFreeFloorPercent"]//100//m["alignBytes"])*m["alignBytes"]))

def reserve(v,role,total):
    sz=v["sizing"];r={x["id"]:x for x in sz["roles"]}[role]
    return min(total//2,max(total*r["reservePercent"]//100,min(r["reserveFloorBytes"],total*sz["reserveFloorMaxPercent"]//100),host_floor(v["machine"],total)))

def partition(v,row):
    inner=reserve(v,row["role"],row["volume"]["total"]);outer=reserve(v,row["role"],row["host"]["total"])
    return [row["volume"]["total"],min(row["volume"]["free"],max(0,row["host"]["free"]-outer)+inner),inner]

v=json.load(sys.stdin)
print(json.dumps([partition(v,row) for row in v["rows"]]))

import json,sys

def verdict(row,gib):
    size=row["capacityGib"]*gib
    if size!=int(size) or size%gib or not 8*gib<=size<=row["declaredGib"]*gib: return "capacity"
    names=set(row["entries"] or [])
    if names&{"image.json","fixed.dir","fixed.dmg"}: return "receipt"
    if names-{"m"} or row["mounted"]: return "content"
    return {"free":"born"}.get(row["use"],row["use"])

fixture=json.load(open(sys.argv[1],encoding="utf8"))
print(json.dumps([verdict(row,fixture["gib"]) for row in fixture["verdicts"]]))

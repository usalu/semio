import json,math,sys

def nxt(policy,case):
    step,base,out=case["step"],case["base"],case["outcome"]
    if out is None or not out["complete"]:return step
    if out["freed"]>=step*policy["fullShare"]:return min(max(policy["ceilingBytes"],base),math.ceil(step*policy["growthFactor"]))
    if out["freed"]<step*policy["shrinkBelowShare"]:return max(base,step//policy["growthFactor"])
    return step

def walk(policy,case):
    step,base,rows=case["start"],case["base"],[]
    for garbage in case["garbage"]:
        freed=min(step,garbage)
        step=nxt(policy,{"step":step,"base":base,"outcome":{"freed":freed,"complete":True}})
        rows.append(step)
    return rows

fixture=json.load(open(sys.argv[1]))
policy=fixture["policy"]
print(json.dumps({"next":[nxt(policy,c) for c in fixture["next"]],"walk":[walk(policy,c) for c in fixture["walk"]]}))

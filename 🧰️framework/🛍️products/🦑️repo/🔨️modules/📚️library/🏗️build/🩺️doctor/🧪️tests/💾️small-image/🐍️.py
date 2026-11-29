import json,sys
MIB=1048576
def target(declared,percent,free,need):
    share=(free*percent//100)//MIB*MIB
    wanted=-(-need//MIB)*MIB
    return max(min(declared,64*MIB),min(declared,max(share,wanted)))
def decide(f):
    need,cap=f["needBytes"],f["capacityBytes"]
    if need<=0 or cap>=need:
        return {"kind":"none"}
    free=f["hostFreeBytes"]
    goal=target(f["declaredBytes"],f["hostSharePercent"],0 if free is None else free,need)
    if goal<=cap:
        return {"kind":"small","reason":"declared"}
    if free is not None and free<goal-f["usedBytes"]:
        return {"kind":"small","reason":"host-short"}
    return {"kind":"grow","targetBytes":goal}
if __name__=="__main__":
    data=json.load(sys.stdin)
    print(json.dumps({case["name"]:decide(case["facts"]) for case in data["cases"]}))

import json,sys
v=json.load(sys.stdin)
out=[]
for s in v["scenarios"]:
    if s["kind"]=="pinned":
        if s["pinned"]:out.append({"after":"queued","again":"taken" if s["returns"] else "waiting"})
        else:out.append({"after":"failed","again":"none"})
    elif s["kind"]=="lease":
        limit=v["leaseSeconds"]*(v["busyLeaseFactor"] if s["running"] else 1)
        out.append({"lost":s["silentSeconds"]>limit})
    else:
        keep=v["operationLingerSeconds"]*1000 if s["operation"] else 0
        out.append({"cancelled":s["afterMilliseconds"]>=keep})
print(json.dumps(out))

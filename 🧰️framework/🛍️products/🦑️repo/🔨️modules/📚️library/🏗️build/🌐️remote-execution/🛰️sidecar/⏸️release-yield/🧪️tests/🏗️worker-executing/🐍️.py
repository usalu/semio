import json,sys
v=json.load(sys.stdin);stale=v["staleMilliseconds"];now=v["nowMs"]
def judge(c):
    r=c["row"]
    if not isinstance(r,dict):return False
    if r.get("version")!=1:return False
    age=now-r["updatedMs"]
    return r["running"]>0 and 0<=age<=stale and c["alive"]
print(json.dumps([judge(c) for c in v["cases"]]))

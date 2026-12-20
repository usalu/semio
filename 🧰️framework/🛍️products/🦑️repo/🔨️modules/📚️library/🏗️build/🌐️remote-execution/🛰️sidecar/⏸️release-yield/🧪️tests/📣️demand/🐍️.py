import json,sys
v=json.load(sys.stdin);stale=v["staleMilliseconds"];heavy=v["heavyStages"];now=v["nowMs"]
def whole(x):return isinstance(x,int) and not isinstance(x,bool) and x>=0 or (isinstance(x,float) and x==int(x) and x>=0)
def judge(c):
    r=c["row"]
    if c["stage"] not in heavy or not isinstance(r,dict) or r.get("version")!=1:return False
    if not all(whole(r[k]) for k in("queued","pinned","declined")):return False
    age=now-r["updatedMs"]
    return r["queued"]+r["pinned"]+r["declined"]>0 and 0<=age<=stale and c["alive"]
print(json.dumps([judge(c) for c in v["cases"]]))

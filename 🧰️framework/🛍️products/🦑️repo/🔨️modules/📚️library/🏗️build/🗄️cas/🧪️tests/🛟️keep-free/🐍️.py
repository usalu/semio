import json,sys
# Model of the cap in force: what the store may hold, what refuses a write, the reserve and the room kept free.
def host_floor(m,total):
    return min(m["hostFreeFloorBytes"],max(m["alignBytes"],(total*m["hostFreeFloorPercent"]//100//m["alignBytes"])*m["alignBytes"]))
def judge(v,row):
    sz=v["sizing"];roles={r["id"]:r for r in sz["roles"]};r=roles[row["role"]]
    total,free,store=row["total"],row["free"],row["store"]
    need=v["budget"]["largestNeedBytes"];derived=need*v["factor"];ok=total>=(derived+need)*v["budget"]["minimumTotalFactor"]
    headroom=max(host_floor(v["machine"],total),derived if ok else -(-total*(100-int(v["highUsedPercent"]))//100))
    floor=sz["transientBytes"]+r["releases"]*sz["releaseBytes"]+(sz["serverBytes"] if r["server"] else 0)
    room=float("inf") if store is None else store+max(0,free-headroom)
    claim=0 if store is None else room*r["freePercent"]//100
    step=v["machine"]["alignBytes"];minimum=v["minimumCapBytes"]
    wanted=max(minimum,min(max(total*r["sharePercent"]//100,floor,claim),room))
    share=v["machine"].get("hostSharePercent");ceiling=float("inf") if share is None else max(step,(total*share//100//step)*step)
    proportional=min(v["capBytes"],ceiling,max(minimum,int(wanted//step)*step))
    bound=total*sz["reserveFloorMaxPercent"]//100
    reserve=min(total//2,max(total*r["reservePercent"]//100,min(r["reserveFloorBytes"],bound),host_floor(v["machine"],total)))
    keep=min(r.get("keepFreeBytes",0),bound)
    leaving=lambda untouched: proportional if store is None else min(proportional,max(minimum,((store+free-untouched)//step)*step))
    return {"limit":int(leaving(max(reserve,keep))),"refusal":int(leaving(reserve)),"reserve":int(reserve),"keep":int(keep)}
v=json.load(sys.stdin)
print(json.dumps([judge(v,row) for row in v["rows"]]))

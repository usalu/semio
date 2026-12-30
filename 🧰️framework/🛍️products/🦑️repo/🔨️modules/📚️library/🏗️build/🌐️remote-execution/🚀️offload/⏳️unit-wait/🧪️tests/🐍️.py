"""🐍️ Independent limits and day sums of the wait for a worker, from the shared vectors on standard input: {"policy":…,"limits":[…],"records":[…]}. Prints both as JSON."""
import bisect,json,math,sys
data=json.load(sys.stdin);limit=data["policy"]["limit"];edges=[seconds*1000 for seconds in data["policy"]["record"]["bucketSeconds"]]
def wait(home):
    if home is None or home<0:return limit["unknownMilliseconds"]
    return sorted((limit["floorMilliseconds"],math.ceil(home),limit["capMilliseconds"]))[1]
def total(way):
    rows=[row for row in data["records"] if row["way"]==way];buckets=[0]*(len(edges)+1);reasons={}
    for row in rows:
        buckets[bisect.bisect_right(edges,row["waitedMs"])]+=1
        if "reason" in row:reasons[row["reason"]]=reasons.get(row["reason"],0)+1
    known=[row["homeMs"] for row in rows if "homeMs" in row]
    return {"count":len(rows),"buckets":buckets,"waitedMs":sum(row["waitedMs"] for row in rows),"measured":len(known),"homeMs":sum(known),"workerMs":sum(row.get("workerMs",0) for row in rows),"reasons":reasons}
print(json.dumps({"limits":[wait(row["homeMs"]) for row in data["limits"]],"worker":total("worker"),"home":total("home")}))

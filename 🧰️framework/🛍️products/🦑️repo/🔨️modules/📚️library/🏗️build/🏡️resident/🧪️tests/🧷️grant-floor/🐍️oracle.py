"""Independent oracle of the measured booking floor: plain integer arithmetic, no shared code with the slice limit module."""
import json,math,sys
def booking(policy,row):
    host=row.get("hostMegabytes",0)
    capped=host*policy["hostCapBasisPoints"]//10000 if host>0 else math.inf
    left=row.get("serviceLeftMegabytes",math.inf)
    reachable=min(capped,max(left,64))
    measured=row.get("measuredMegabytes",0)
    floor=min(-(-measured*policy["measuredBasisPoints"]//10000),reachable) if measured>0 else 0
    asked=row["declaredMegabytes"] if "declaredMegabytes" in row else max(min(min(policy["maximumMegabytes"],capped),row.get("learnedMegabytes",0)),policy["unlearnedMegabytes"])
    wanted=max(floor,max(0,min(asked,max(capped,policy["minimumMegabytes"]),max(left,64))))
    return {"wantedMegabytes":int(wanted),"minimumMegabytes":int(max(floor,min(policy["minimumMegabytes"],wanted)))}
data=json.load(sys.stdin)
def floor(policy,row,host):
    return min(-(-row["usedMegabytes"]*policy["measuredBasisPoints"]//10000),host*policy["hostCapBasisPoints"]//10000)
replay=data["replay"]
nested=data["nestedReadmission"]
external=data["externalKill"]
def expired_bookings(row):
    policy=data["policy"]
    cap=min(policy["maximumMegabytes"],policy["hostCapBasisPoints"]*row["hostMegabytes"]//10000)
    demand=min(cap,-(-row["usedMegabytes"]*row["headroomBasisPoints"]//10000))
    learned=-(-row["learnedMegabytes"]*policy["measuredBasisPoints"]//10000)
    limits=[math.inf] if row["changedLimitMegabytes"] is None else [math.inf,row["changedLimitMegabytes"]-row["serviceMarginMegabytes"]]
    asks=[max(demand,booking(policy,{"hostMegabytes":row["hostMegabytes"],"measuredMegabytes":row["usedMegabytes"],"learnedMegabytes":learned,"serviceLeftMegabytes":limit})["wantedMegabytes"]) for limit in limits]
    return {"measuredMinimum":floor(policy,row,row["hostMegabytes"]),"expiredBookings":[[row["parent"],row["waitMilliseconds"],value] for value in dict.fromkeys(asks)]}
external_can_retry=external["usedMegabytes"]<=external["reservedMegabytes"] and external["retryMegabytes"]>=data["policy"]["minimumMegabytes"]
print(json.dumps({"admissionExpiry":[expired_bookings(row) for row in data["admissionExpiry"]],"externalCanRetry":external_can_retry,"nestedReadmission":{"minimumMegabytes":floor(data["policy"],nested,nested["hostMegabytes"]),"waitMilliseconds":nested["waitMilliseconds"]},"bookings":[booking(data["policy"],row["input"]) for row in data["bookings"]],"replay":[floor(data["policy"],row,replay["hostMegabytes"]) for row in replay["attempts"]]}))

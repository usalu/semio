import json,sys

DECLARED=4*1073741824

def footprint(lanes,flavour):
    seen=[(lane.get("bytes") or 0) for lane in lanes if lane.get("flavour")==flavour]
    top=max(seen,default=0)
    return top if top>0 else DECLARED

def verdict(row):
    lanes,chosen,free=row["lanes"],row["chosen"],row["freeBytes"]
    if free is None:return None
    reserved=sum(max(0,footprint(lanes,lane.get("flavour"))-(lane.get("bytes") or 0)) for lane in lanes if lane.get("claimed") and lane["id"]!=chosen)
    if reserved==0:return None
    own=next((lane for lane in lanes if lane["id"]==chosen),None)
    need=max(0,footprint(lanes,row["flavour"])-((own or {}).get("bytes") or 0))
    reclaimable=sum((lane.get("bytes") or 0) for lane in lanes if not lane.get("claimed") and not lane.get("held") and not lane.get("product") and not lane.get("retained") and lane["id"]!=chosen)
    if need+reserved<=free+reclaimable:return None
    return {"needBytes":need,"reservedBytes":reserved,"freeBytes":free,"reclaimableBytes":reclaimable}

def demand(row):
    return max(row["capacityBytes"],row["observedBytes"]) if row["full"] else row["observedBytes"]

corpus=json.load(open(sys.argv[1],encoding="utf8"))
print(json.dumps({"admission":[verdict(row) for row in corpus["admission"]],"demand":[demand(row) for row in corpus["demand"]]}))

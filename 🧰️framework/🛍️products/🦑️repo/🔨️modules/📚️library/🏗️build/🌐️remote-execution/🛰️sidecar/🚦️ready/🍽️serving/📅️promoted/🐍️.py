"""📅️ Independent model of reading a stored promotion record: decides from the schema (`Promoted`), the readiness schema (`ServingPolicy`) and the vectors given as arguments whether each record is a fresh `Promoted` of the origin, and prints the records as JSON.
@see ./🧬️schema/🔣️.json
@see ../../🧬️schema/🔣️.json
@see ./🧪️vectors.json
"""
import json,re,sys
FRESH=json.load(open(sys.argv[2],encoding="utf-8"))["definitions"]["ServingPolicy"]["const"]["freshMilliseconds"]
SHAPE=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["Promoted"]
LATEST=SHAPE["properties"]["promotedAtMs"]["maximum"]
VECTORS=json.load(open(sys.argv[3],encoding="utf-8"))

def whole(value,high=2**53-1):
    return type(value) is int and 1<=value<=high

def record_of(record,origin,now):
    if not isinstance(record,dict) or set(record)!=set(SHAPE["required"]):return None
    if type(record["version"]) is not int or record["version"]!=1 or record["origin"]!=origin:return None
    if not whole(record["updatedMs"]) or now-record["updatedMs"]>=FRESH or not whole(record["promotedAtMs"],LATEST):return None
    if not isinstance(record["digest"],str) or not re.fullmatch("[0-9a-f]{64}",record["digest"]):return None
    if record["behindSinceMs"] is not None and not whole(record["behindSinceMs"],LATEST):return None
    return record

print(json.dumps([record_of(case["record"],VECTORS["origin"],VECTORS["nowMs"]) for case in VECTORS["cases"]]))

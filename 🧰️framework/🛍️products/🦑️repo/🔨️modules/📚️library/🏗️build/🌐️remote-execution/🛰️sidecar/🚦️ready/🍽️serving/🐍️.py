"""🍽️ Independent model of reading a stored serve verdict: decides from the readiness schema (`ServingPolicy`, `ServingReason`) and the vectors given as arguments whether each record is a fresh `Serving` of the origin, and prints the verdicts as JSON.
@see ../🧬️schema/🔣️.json
@see ./🧪️vectors.json
"""
import json,sys
DEFINITIONS=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]
POLICY,REASONS=DEFINITIONS["ServingPolicy"]["const"],DEFINITIONS["ServingReason"]["enum"]
VECTORS=json.load(open(sys.argv[2],encoding="utf-8"))

def whole(value,low):
    return type(value) is int and low<=value<=2**53-1

def verdict_of(record,origin,now):
    if not isinstance(record,dict) or set(record)!={"version","origin","updatedMs","verdict"}:return None
    if type(record["version"]) is not int or record["version"]!=1 or record["origin"]!=origin:return None
    updated,verdict=record["updatedMs"],record["verdict"]
    if not whole(updated,1) or updated>now or now-updated>=POLICY["freshMilliseconds"]:return None
    if not isinstance(verdict,dict) or set(verdict)!={"serves","reason","detail","en","de"}:return None
    if type(verdict["serves"]) is not bool or verdict["reason"] not in REASONS or not isinstance(verdict["detail"],str):return None
    if not all(isinstance(verdict[key],str) and verdict[key] for key in ("en","de")):return None
    return {key:verdict[key] for key in ("serves","reason","detail","en","de")}

print(json.dumps([verdict_of(case["record"],VECTORS["origin"],case["nowMs"]) for case in VECTORS["cases"]],ensure_ascii=False))

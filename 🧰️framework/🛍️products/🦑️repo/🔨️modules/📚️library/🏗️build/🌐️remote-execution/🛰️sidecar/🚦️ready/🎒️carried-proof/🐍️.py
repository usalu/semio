import json,re,sys
schema=json.load(open(sys.argv[1],encoding="utf8"))["definitions"];vectors=json.load(open(sys.argv[2],encoding="utf8"))
P=schema["Policy"]["const"]
def holds(row,now,generation):return row is not None and generation is not None and row["generation"]==generation and 0<=now-row["atMs"]<=P["maximumAgeMilliseconds"]
def status(i):
    row=(i["proof"] or {}).get("published")
    if not holds(row,i["now"],i["generation"]):return None
    return {"state":"ready","ready":True,**{key:row[key] for key in ("digest","readyMs","degraded")}}
def probes(i):
    row=(i["proof"] or {}).get("round");own=i["own"]
    if not holds(row,i["now"],i["generation"]):return own
    merged=dict(row["probes"]);merged.update(own or {});return merged
def base(proof):return proof or {"version":1,"published":None,"round":None}
def published(i):
    proof=base(i["proof"]);old=proof["published"];s=i["status"];at=i["evidenceMs"];generation=i["generation"]
    if s.get("ready") is False:return None if old is None else {**proof,"published":None}
    if s.get("ready") is not True or at is None or generation is None or "digest" not in s:return None
    new={"atMs":at,"generation":generation,"digest":s["digest"],"readyMs":s.get("readyMs"),"degraded":s.get("degraded")}
    if old is not None and 0<=at-old["atMs"]<P["refreshMilliseconds"] and {**old,"atMs":0}=={**new,"atMs":0}:return None
    return {**proof,"published":new}
def round_(i):
    proof=base(i["proof"]);new=i["round"];old=proof["round"]
    if new is None or old is not None and old["atMs"]==new["atMs"]:return None
    return {**proof,"round":new}
print(json.dumps({"status":[status(c["input"]) for c in vectors["carried"]],"probes":[probes(c["input"]) for c in vectors["carried"]],"published":[published(c["input"]) for c in vectors["published"]],"round":[round_(c["input"]) for c in vectors["round"]]},ensure_ascii=False))

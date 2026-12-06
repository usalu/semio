"""🛡️ Executable proposed retention policy; no filesystem or product effects."""
import json,re,sys

def evaluate(snapshot):
    refusal={"status":"refuse","retire":[]}
    try:
        roots=snapshot["roots"]
        rows=snapshot["generations"]
        if set(roots)!={"current","dispatch","nativeDispatch","pendingDispatch"} or roots["current"] is None:
            return refusal
        valid_id=lambda value:isinstance(value,str) and re.fullmatch(r"[a-f0-9]{64}",value) is not None
        by_id={}
        for row in rows:
            if set(row)!={"id","sealedAt","metadata"} or not valid_id(row["id"]) or row["id"] in by_id or row["metadata"]!="valid" or type(row["sealedAt"]) is not int or row["sealedAt"]<0:
                return refusal
            by_id[row["id"]]=row
        protected=set()
        for name,record in roots.items():
            if record is None:
                if name=="current":return refusal
                continue
            keys={"version","generation","source","mode"} if name=="current" else {"version","generation","digest"}
            if not isinstance(record,dict) or set(record)!=keys or record["version"]!=1 or not valid_id(record["generation"]) or record["generation"] not in by_id:
                return refusal
            if name=="current":
                if record["mode"] not in ("prototype","release") or not isinstance(record["source"],str) or not record["source"]:return refusal
            elif not valid_id(record["digest"]):return refusal
            protected.add(record["generation"])
        floor=snapshot["rollbackFloor"]
        cutoff=snapshot["retireBefore"]
        if type(floor) is not int or floor<0 or type(cutoff) is not int or cutoff<0:return refusal
        ordered=sorted((r for r in rows if r["id"] not in protected),key=lambda r:(-r["sealedAt"],r["id"]))
        protected.update(r["id"] for r in ordered[:floor])
        for lease in snapshot["leases"]:
            if set(lease)!={"generation","state"} or not valid_id(lease["generation"]) or lease["generation"] not in by_id or lease["state"] not in ("live","expired"):
                return refusal
            if lease["state"]=="live":protected.add(lease["generation"])
        return {"status":"ok","retire":[r["id"] for r in rows if r["id"] not in protected and r["sealedAt"]<cutoff]}
    except (KeyError,TypeError):
        return refusal

fixture=json.load(sys.stdin)
assert fixture["version"]==1
result=[evaluate(case["snapshot"]) for case in fixture["cases"]]
for case,actual in zip(fixture["cases"],result):
    assert actual==case["expected"],(case["name"],actual,case["expected"])
json.dump(result,sys.stdout)

import json,pathlib,sys

request=json.load(sys.stdin)
vectors=request["vectors"]
bounds=json.loads(pathlib.Path(request["schema"]).read_text(encoding="utf-8"))["$defs"]["Retention"]["const"]
limit=min(bounds["maximumTotalBytes"],vectors["capacityBytes"]*bounds["maximumImageShareBasisPoints"]//10000)
out=[]
for scenario in vectors["scenarios"]:
    held={holder["scope"] for holder in scenario.get("holders",[]) if holder["alive"]}
    kept=[]
    for file in scenario["files"]:
        if file["scope"] not in held:
            if file.get("staging"):
                if file["ageSeconds"]*1000>bounds["abandonedTemporaryMilliseconds"]:
                    continue
            elif file["format"]!="current":
                continue
        kept.append(file)
    total=sum(file["bytes"] for file in kept)
    for file in sorted(kept,key=lambda row:-row["ageSeconds"]):
        if total<=limit:
            break
        if file["scope"] not in held and not file.get("staging"):
            kept.remove(file)
            total-=file["bytes"]
    out.append(sorted(file["name"] for file in kept))
print(json.dumps({"limit":limit,"kept":out}))

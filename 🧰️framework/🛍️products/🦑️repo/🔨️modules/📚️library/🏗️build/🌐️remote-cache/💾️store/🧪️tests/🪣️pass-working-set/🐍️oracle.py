import json,sys
data=json.load(sys.stdin)
sizes=data["sizes"]
seen=set()
for refs in data["entries"]:
    for h in refs:
        seen.add(h)
print(json.dumps({"referencedBytes":sum(sizes.get(h,0) for h in seen),"distinct":len(seen)}))

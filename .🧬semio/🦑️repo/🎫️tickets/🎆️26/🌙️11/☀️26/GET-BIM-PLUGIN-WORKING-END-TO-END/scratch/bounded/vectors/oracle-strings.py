"""Independent oracle of the string table: ids are dense in first occurrence order and a text always answers the id of its first occurrence."""
import json,sys
doc=json.load(sys.stdin)
out=[]
for case in doc["cases"]:
    seen={};ids=[]
    for t in case["texts"]:
        if t not in seen: seen[t]=len(seen)
        ids.append(seen[t])
    out.append({"ids":ids,"size":len(seen)})
print(json.dumps(out))

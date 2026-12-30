"""🧫️ Checks that every solid of the asset and of every rendition of a plant, at every scale, belongs to exactly one tissue of a season file: coverage.py <asset> <season.json>."""
import json,sys
from collections import Counter
S="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage"
a,path=sys.argv[1],sys.argv[2]
tissues=json.load(open(path))["season"]["tissues"]
holds=lambda t,s: s["material"] in t["materials"] and ("ids" not in t or any((s["id"]==p[:-1]) if p.endswith("$") else s["id"].startswith(p) for p in t["ids"]))
def run(name,volumes):
    for d in ["50","100","200","500"]:
        v=volumes.get(d)
        if not v or "body" not in v: continue
        c=Counter()
        for s in v["body"]:
            m=[t["id"] for t in tissues if holds(t,s)]
            if len(m)!=1: print(f"  {name} 1:{d} {s['id']} ({s['material']}): {m or 'no tissue'}")
            for i in m: c[i]+=1
        print(f"{name:11s} 1:{d:3s}", dict(c))
run("asset",json.load(open(f"{S}/🗂️catalog/🌳️vegetation/{a}/🔣️.json"))["asset"]["volumes"])
for st in ["goofy","aquarell","manga","futuristic","retro"]:
    run(st,json.load(open(f"{S}/🗂️catalog/🌳️vegetation/{a}/🎭️styles/{st}/🔣️.json"))["rendition"]["volumes"])

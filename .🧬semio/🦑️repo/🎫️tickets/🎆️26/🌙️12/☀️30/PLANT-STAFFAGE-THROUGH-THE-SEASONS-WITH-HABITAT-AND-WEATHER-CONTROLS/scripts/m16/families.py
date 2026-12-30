"""🗂️ Lists the id families (material, id pattern, bone pattern, count) of the asset and of every rendition of a plant at every scale."""
import json,re,sys
from collections import Counter
S="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage"
a=sys.argv[1]
pat=lambda s:re.sub(r"[0-9]+","#",s)
def show(name,volumes):
    fam={}
    for d in ["50","100","200","500"]:
        v=volumes.get(d)
        if not v or "body" not in v: continue
        for s in v["body"]:
            k=(s["material"],pat(s["id"]),pat(s["bone"]))
            fam.setdefault(k,{})[d]=fam.setdefault(k,{}).get(d,0)+1
    print("==",name)
    for (m,i,b),c in sorted(fam.items()):
        print(f"  {m:22s} {i:26s} on {b:14s} "+" ".join(f"{d}:{n}" for d,n in c.items()))
show("asset",json.load(open(f"{S}/🗂️catalog/🌳️vegetation/{a}/🔣️.json"))["asset"]["volumes"])
for st in ["goofy","aquarell","manga","futuristic","retro"]:
    show(st,json.load(open(f"{S}/🗂️catalog/🌳️vegetation/{a}/🎭️styles/{st}/🔣️.json"))["rendition"]["volumes"])

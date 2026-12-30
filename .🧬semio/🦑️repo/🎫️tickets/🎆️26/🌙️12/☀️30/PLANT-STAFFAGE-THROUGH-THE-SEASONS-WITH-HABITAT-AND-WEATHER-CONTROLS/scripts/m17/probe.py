"""🔬️ Structure of a plant asset: rig, materials, solids per scale by material and id stem, shapes by material."""
import json,sys,re,collections
S='/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage'
a=json.load(open(f"{S}/🗂️catalog/🌳️vegetation/{sys.argv[1]}/🔣️.json"))["asset"]
print("keys",list(a.keys()))
print("materials",[(m["id"],m.get("colour")) for m in a["materials"]])
print("regions",[r["id"] for r in a["thermal"]["regions"]])
print("poses",[p["id"] for p in a.get("poses",[])], a["presentation"])
bones=a["rig"]["bones"]; print("bones",len(bones)); 
if "-v" in sys.argv:
    for b in bones: print("  ",json.dumps(b)[:260])
stem=lambda i: re.sub(r'\d+','#',i)
for k in ["500","200","100","50"]:
    v=a["volumes"][k]; r=a["representations"][k]
    print("==",k,v["status"],r["status"])
    if v["status"]!="authored": continue
    c=collections.Counter((s["material"],s["kind"],s.get("role"),stem(s["id"]),stem(s["bone"])) for s in v["body"])
    for x,n in sorted(c.items()): print("  solid",n,x)
    print("  volume keys",list(v.keys()), "thermal",len(v["thermal"]),"structure",len(v["structure"]))
    if r["status"]=="authored":
        for view,sh in r["geometry"].items():
            c=collections.Counter((s.get("material"),s.get("region"),s["kind"],s.get("role"),stem(s["id"])) for s in sh)
            print("  view",view,len(sh))
            if "-s" in sys.argv:
                for x,n in sorted(c.items(),key=str): print("     ",n,x)

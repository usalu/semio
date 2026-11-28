import json,re,sys
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/wave-1127/🗑️generated/H159/"
seen={}
for l in open(G+sys.argv[1]):
    r=json.loads(l)
    if r.get("kind")=="ran": seen[r["file"]]=r
for f,r in seen.items():
    name="/".join(f.split("/")[-3:-1])
    print(name,r["origin"],r["status"],r["pass"],r["fail"])
    if r["status"]!="passed" and len(sys.argv)>2:
        t=r.get("tail") or ""
        print("  "+"\n  ".join(x[:300] for x in t.split("\n") if re.search(r"error:|\(fail\)|Expected|Received|Error",x))[:2200])

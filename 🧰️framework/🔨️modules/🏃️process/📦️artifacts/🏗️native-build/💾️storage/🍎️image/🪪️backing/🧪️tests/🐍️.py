import json,sys
spec=json.load(sys.stdin)
def admitted(c):
    if c["format"]=="asif": return True
    return c["declaredSize"] is not None and c["declaredSize"]==c["actualSize"]
def policy(p): return "asif" if p["platform"]=="darwin" and p["darwinMajor"]>=25 else "raw"
def receipt(r): return {"format":"asif"} if r["format"]=="asif" else {"format":"raw","size":r["size"]}
def matches(m):
    r=m["receipt"];f=r.get("format","raw")
    if f not in ("raw","asif"): return False
    if (f=="asif")==("size" in r): return False
    if f!=m["file"]: return False
    return True if f=="asif" else r["size"]==m["fileSize"]
print(json.dumps({"matches":[matches(m) for m in spec["matches"]],"sizes":[admitted(c) for c in spec["sizes"]],"policies":[policy(p) for p in spec["policies"]],"rebirths":[(r["declared"] or "raw")!=r["policy"] for r in spec["rebirths"]],"receipts":[receipt(r) for r in spec["receipts"]]}))

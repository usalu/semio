import sys,json
want=sys.argv[2:] 
for l in open(sys.argv[1]):
    r=json.loads(l)
    if r.get("kind")!="ran": print("NOT RAN",r.get("reason"));continue
    t=r.get("tail") or ""
    name=r["file"].split("proof/")[1].split("/")[0]
    if want and name not in want: continue
    i=t.rfind("=====H171"); j=t.rfind("=====END")
    print("##",name,r["origin"],r["seconds"]); print((t[i:j] if i>=0 else "NOMARK "+t[-800:]))

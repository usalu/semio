import json,sys
a=json.loads(sys.argv[1])
def case(v):
    rows={n:dict(r) for n,r in v["records"].items()}
    for n in v["invalidate"]:
        if n in rows:rows[n]["invalidated"]=True
    done=[n for n in a["stages"] if n in rows and not rows[n].get("invalidated") and rows[n]["d"]=="c"]
    stale=[n for n in a["stages"] if n not in done]
    ok=all(n in rows and rows[n]["age"]<=a["maximum"] for n in stale)
    return {"done":done,"refresh":stale if stale and ok else None,"rows":sorted(rows)}
print(json.dumps([case(v) for v in a["vectors"]]))

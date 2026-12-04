import json,sys
data=json.load(sys.stdin)
rows={r["project"]+":"+r["target"]:r["owners"] for r in data["rows"]}
out=[]
for sel in data["selections"]:
    if sel["kind"]=="all":
        out.append(None);continue
    if sel["kind"]=="tasks":
        names=[t["project"]+":"+t["target"] for t in sel["tasks"]]
    else:
        names=[p+":"+t for p in sel["projects"] for t in sel.get("targets",["*"])]
    declared=[rows.get(n) for n in names]
    total=sum(v for v in declared if v is not None)
    out.append({"target":" ".join(names),"limit":max(total,data["fallback"] if None in declared else 0)})
json.dump(out,sys.stdout)

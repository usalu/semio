import json,sys
data=json.load(sys.stdin)
rows={r["project"]+":"+r["target"]:r for r in data["rows"]}
def declared_of(name,path=()):
    row=rows.get(name)
    if row is None: return None
    if "aggregate" not in row: return row["owners"]
    if name in path: raise SystemExit("cycle")
    return sum(v if (v:=declared_of(n,path+(name,))) is not None else data["fallback"] for n in row["aggregate"])
out=[]
for sel in data["selections"]:
    if sel["kind"]=="all":
        out.append(None);continue
    if sel["kind"]=="tasks":
        names=[t["project"]+":"+t["target"] for t in sel["tasks"]]
    else:
        names=[p+":"+t for p in sel["projects"] for t in sel.get("targets",["*"])]
    declared=[declared_of(n) for n in names]
    total=sum(v for v in declared if v is not None)
    out.append({"target":" ".join(names),"limit":max(total,data["fallback"] if None in declared else 0)})
json.dump(out,sys.stdout)

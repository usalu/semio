import json,sys,hashlib
d=json.load(sys.stdin)
owners={o["name"]:o for o in d["owners"]}
def pre(o,t):
    out=[]
    for e in o["targets"].get(t,[]):
        if isinstance(e,str):
            if e.startswith("^"): out+=[x+":"+e[1:] for x in o["dependencies"]]
            else: out.append(e if ":" in e else o["name"]+":"+e)
        else:
            ps=o["dependencies"] if e.get("dependencies") else [o["name"]] if "projects" not in e else ([e["projects"]] if isinstance(e["projects"],str) else e["projects"])
            out+=[p+":"+e["target"] for p in ps]
    out+=o.get("generated",{}).get(t,[])
    return out
def scope(tasks):
    seen=set(tasks);ow={t.rsplit(":",1)[0] for t in tasks};q=list(tasks)
    while q:
        t=q.pop();n,g=t.rsplit(":",1)
        if g not in owners[n]["targets"]: continue
        for x in pre(owners[n],g):
            ow.add(x.rsplit(":",1)[0])
            if x not in seen: seen.add(x);q.append(x)
    return sorted(ow)
prod={}
for n in sorted(owners):
    for t in sorted(owners[n]["targets"]):
        prod[n+":"+t]=sorted({x for x in pre(owners[n],t) if x.rsplit(":",1)[0] in owners and x.rsplit(":",1)[1] in owners[x.rsplit(":",1)[0]]["targets"]})
L=d["limits"];fails=[]
for r in d["rows"]:
    for k in("bytes","lines"):
        if r[k]>L[k]: fails.append([r["file"],k,r[k],L[k],r[k]-L[k]])
    for f in r.get("features",[]):
        if f not in L["features"]: fails.append([r["file"],"feature",f,",".join(L["features"]),1])
fails.sort(key=lambda x:(x[0],x[1],str(x[2])))
tight=min([L[k]-r[k] for r in d["rows"] for k in("bytes","lines") if r[k]<=L[k]])
print(json.dumps({"scopes":[scope(t) for t in d["scopes"]],"producers":prod,"failures":fails,"tightest":tight}))

"""🕸️ Lists the closure of one repo target from the checked-in project files, without the graph service."""
import json,sys,os,subprocess
root,start=sys.argv[1:3]
files=subprocess.run(['git','-C',root,'ls-files','-z','--','*project.json'],capture_output=True,check=True).stdout.decode('utf8','surrogateescape').split('\0')
projects={}
for p in files:
    if p.endswith("project.json"):
        try: d=json.load(open(os.path.join(root,p),encoding="utf8"))
        except (OSError,ValueError) as e: print("unreadable",p,e,file=sys.stderr); continue
        if "name" in d: projects[d["name"]]=(p,d)
seen={}; missing=set()
def split(x,own):
    if isinstance(x,dict):
        ps=x.get("projects"); t=x.get("target")
        return [(q,t) for q in ([ps] if isinstance(ps,str) else ps or [own])]
    if x.startswith("^"): return [("^",x[1:])]
    return [tuple(x.rsplit(":",1))] if ":" in x else [(own,x)]
def visit(p,t):
    if (p,t) in seen: return
    entry=projects.get(p,(None,{}))[1].get("targets",{}).get(t)
    if entry is None: missing.add(f"{p}:{t}"); return
    deps=[y for x in entry.get("dependsOn",[]) for y in split(x,p)]
    seen[p,t]=(entry,deps)
    for y in deps: visit(*y)
visit(*start.rsplit(":",1))
memo={}
def depth(k):
    if k not in seen: return 0
    if k not in memo: memo[k]=0; memo[k]=1+max([depth(tuple(y)) for y in seen[k][1]] or [0])
    return memo[k]
for k in sorted(seen,key=lambda k:(depth(k),k)):
    e,deps=seen[k]; m=e.get("metadata",{}).get("semio",{})
    extra={x:m[x] for x in m if x not in("dashboard","cache","componentPassV1","release")}
    print(depth(k),f"{k[0]}:{k[1]}","cache="+str(e.get("cache")),"deps="+str(len(deps)),(e.get("options",{}).get("command") or "")[:150],json.dumps(extra,ensure_ascii=False)[:300],sep=" | ")
print("tasks",len(seen),"missing",sorted(missing))

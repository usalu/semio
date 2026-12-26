"""🔒️ Checks that every manifest of one Cargo workspace under ROOT loads, and writes the path-crate corrections of its Cargo.lock as a patch. A row keeps an optional dependency only when a feature enabled in that workspace names it, as `cargo --locked` demands. usage: python3 -I workspace-lock.py ROOT PATCH [workspace-folder]"""
import os,sys,glob,collections
from pip._vendor import tomli
ROOT=sys.argv[1]; WS=sys.argv[3] if len(sys.argv)>3 else ""; HUB=os.path.normpath(os.path.join(ROOT,WS))
cache={}
def load(p):
    if p not in cache:
        with open(p,encoding="utf-8") as f: cache[p]=tomli.loads(f.read())
    return cache[p]
def wsroot(m):
    d=load(m); d0=os.path.dirname(m)
    w=d.get("package",{}).get("workspace")
    if w: return os.path.normpath(os.path.join(d0,w,"Cargo.toml"))
    while True:
        c=d0+"/Cargo.toml"
        if os.path.isfile(c) and "workspace" in load(c): return c
        d0=os.path.dirname(d0)
def deps(m):
    d=load(m); w=wsroot(m); wd=load(w).get("workspace",{}).get("dependencies",{})
    tables=[(k,d.get(k,{}),None) for k in ("dependencies","build-dependencies","dev-dependencies")]
    for t,v in d.get("target",{}).items(): tables+=[(k,v.get(k,{}),t) for k in ("dependencies","build-dependencies","dev-dependencies")]
    for kind,table,target in tables:
        for key,spec in table.items():
            spec={"version":spec} if isinstance(spec,str) else dict(spec); base=os.path.dirname(m)
            if spec.pop("workspace",False):
                inherited=wd.get(key)
                if inherited is None: print("NOT IN WORKSPACE",key,os.path.relpath(m,ROOT),"ws=",os.path.relpath(w,ROOT)); continue
                inherited={"version":inherited} if isinstance(inherited,str) else dict(inherited)
                feats=inherited.get("features",[])+spec.get("features",[]); inherited.update({k:v for k,v in spec.items() if k!="features"}); inherited["features"]=feats; spec=inherited; base=os.path.dirname(w)
            path=spec.get("path"); man=os.path.normpath(os.path.join(base,path,"Cargo.toml")) if path else None
            yield dict(kind=kind,key=key,name=spec.get("package",key),manifest=man,optional=spec.get("optional",False),features=spec.get("features",[]),default=spec.get("default-features",spec.get("default_features",True)),target=target,version=spec.get("version"))
def members():
    w=load(HUB+"/Cargo.toml")["workspace"]
    out=[]
    for x in w["members"]:
        for p in (glob.glob(os.path.join(HUB,x)) if "*" in x else [os.path.join(HUB,x)]): out.append(os.path.normpath(p+"/Cargo.toml"))
    return out
def resolve(roots,dev_of_roots=False):
    """feature-aware walk; returns enabled features, parents, activated deps"""
    feats=collections.defaultdict(set); seen={}; parent={}; active=collections.defaultdict(dict)
    queue=[(m,{"default"}|set(load(m).get("features",{}))|{d["key"] for d in deps(m) if d["optional"]} if dev_of_roots else {"default"}) for m in roots]; rootset=set(roots)
    while queue:
        m,want=queue.pop()
        if not os.path.isfile(m): print("MISSING MANIFEST",m); continue
        new=want-feats[m]
        if m in seen and not new: continue
        seen[m]=1; feats[m]|=want
        table=load(m).get("features",{}); on=set(); dep_on=set(); sub=collections.defaultdict(set)
        todo=list(feats[m])
        while todo:
            f=todo.pop()
            if f in on: continue
            on.add(f)
            for e in table.get(f,[]):
                if e.startswith("dep:"): dep_on.add(e[4:])
                elif "/" in e:
                    a,b=e.split("/",1); weak=a.endswith("?"); a=a.rstrip("?"); sub[a].add(b)
                    if not weak: dep_on.add(a)
                else: todo.append(e)
            if f not in table: dep_on.add(f)
        for d in deps(m):
            if d["kind"]=="dev-dependencies" and not (dev_of_roots and m in rootset): continue
            if d["optional"] and d["key"] not in dep_on: continue
            active[m][(d["kind"],d["name"])]=d
            if d["manifest"]:
                w=set(d["features"])|sub.get(d["key"],set())|({"default"} if d["default"] else set())
                parent.setdefault(d["manifest"],(m,d["kind"],d["target"]))
                queue.append((d["manifest"],w))
    return seen,parent,active,feats
def name(m): return load(m)["package"]["name"]
import difflib
src=open(HUB+"/Cargo.lock",encoding="utf-8").read()
lock=tomli.loads(src)["package"]
ms=members(); seen,parent,active,feats=resolve(ms,True)
byname={name(m):m for m in seen}
local={p["name"]:p for p in lock if "source" not in p}
vers=collections.defaultdict(set)
for p in lock: vers[p["name"]].add(p["version"])
def version(m):
    v=load(m)["package"].get("version","0.0.0")
    return v if isinstance(v,str) else load(wsroot(m))["workspace"]["package"]["version"]
for n,m in byname.items(): vers[n].add(version(m))
problems=[]
def ref(n,d):
    if d["manifest"] is None and n not in {p["name"] for p in lock}: problems.append("registry crate not in lock: "+n)
    if len(vers[n])<=1: return n
    if d["manifest"]: return f"{n} {version(d['manifest'])}"
    fit=[v for v in vers[n] if d["version"] and (v==d["version"].lstrip("^=") or v.startswith(d["version"].lstrip("^=")+"."))]
    if len(fit)==1: return f"{n} {fit[0]}"
    problems.append("ambiguous version: "+n+" "+str(d["version"])); return n
def needed(m):
    return {k[1]:d for k,d in active[m].items() if m in ms or k[0]!="dev-dependencies"}
new={}
for n,m in byname.items():
    need=needed(m)
    if n not in local:
        new[n]=(version(m),sorted(ref(a,d) for a,d in need.items())); continue
    have=local[n].get("dependencies",[]); hn={h.split()[0] for h in have}
    out=sorted([h for h in have if h.split()[0] in need]+[ref(a,d) for a,d in need.items() if a not in hn])
    if out!=sorted(have): new[n]=(local[n]["version"],out)
head,*blocks=src.split("\n[[package]]\n")
tail=""
if "\n[[patch" in blocks[-1] or "\n[metadata" in blocks[-1]:
    i=min(x for x in (blocks[-1].find("\n[[patch"),blocks[-1].find("\n[metadata")) if x>=0); tail=blocks[-1][i:]; blocks[-1]=blocks[-1][:i]
def render(n,v,d,source=""):
    t=f'name = "{n}"\nversion = "{v}"\n'+source
    if d: t+="dependencies = [\n"+"".join(f' "{x}",\n' for x in d)+"]\n"
    return t
items=[]
for b in blocks:
    p=tomli.loads("[[package]]\n"+b)["package"][0]; b=b.rstrip("\n")+"\n"
    if "source" not in p and p["name"] in new: v,d=new.pop(p["name"]); b=render(p["name"],v,d)
    items.append([(p["name"],p["version"]),b])
added=sorted(new)
for n in added:
    v,d=new[n]; key=(n,v)
    i=next((i for i,(k,_) in enumerate(items) if k>key),len(items)); items.insert(i,[key,render(n,v,d)])
out=head+"".join("\n[[package]]\n"+b for _,b in items)+tail
diff="".join(difflib.unified_diff(src.splitlines(True),out.splitlines(True),os.path.join("a",WS,"Cargo.lock"),os.path.join("b",WS,"Cargo.lock")))
open(sys.argv[2],"w",encoding="utf-8").write(diff)
print("added packages",len(added),"removed lines",sum(l.startswith("-") and not l.startswith("---") for l in diff.splitlines()),"added lines",sum(l.startswith("+") and not l.startswith("+++") for l in diff.splitlines()))
print("problems",sorted(set(problems)))
# closure of the component in the corrected lock
pk=collections.defaultdict(list)
for p in tomli.loads(out)["package"]: pk[p["name"]].append(p)
missing={d.split()[0] for v in pk.values() for p in v for d in p.get("dependencies",[])}-set(pk)
print("dangling",sorted(missing))
orphan=set(pk)-{d.split()[0] for v in pk.values() for p in v for d in p.get("dependencies",[])}-{name(m) for m in ms}
print("unreferenced non-members (cargo would drop them)",sorted(orphan))

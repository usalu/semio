#!/usr/bin/env python3
"""🪢 The import knot of the library: which files hold the big closures together. Reads the sources below library, process and the other modules they import (static, type-only, re-export and literal dynamic imports, as the compiler follows them), finds the strongly connected parts and says for each candidate edge how much smaller the closures get without it. Reads only; run from the repository root. Usage: import-knot.py [top edges, default 25]"""
import collections,os,re,sys
sys.setrecursionlimit(10**6);R=os.getcwd()+"/";tops=("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library","🧰️framework/🔨️modules/🏃️process","🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree")
pattern=re.compile(r'''(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s*|\bimport\(\s*)["'](\.{1,2}/[^"'\n]+)["']''');skip={"node_modules","target","dist",".cache","🗑️generated",".git"}
def resolve(base,target):
    path=os.path.normpath(os.path.join(os.path.dirname(base),target))
    for tail in("",".ts",".tsx","/index.ts"):
        if os.path.isfile(R+path+tail): break
    else: return None
    path+=tail
    if path.endswith((".mjs",".js",".cjs")):
        declared=re.sub(r"\.(m|c)?js$",lambda m:".d."+(m[1] or "")+"ts",path);return declared if os.path.isfile(R+declared) else None
    return path if path.endswith((".ts",".tsx",".mts",".json")) else None
start=[os.path.join(d,f) for top in tops for d,ds,fs in os.walk(top) if not ds.__setitem__(slice(None),[x for x in ds if x not in skip]) for f in fs if f.endswith((".ts",".tsx",".mts")) and not f.startswith("._")]
graph={};todo=list(start)
while todo:
    path=todo.pop()
    if path in graph: continue
    if path.endswith(".json"): graph[path]=set();continue
    try: text=open(R+path,encoding="utf8",errors="ignore").read()
    except OSError: graph[path]=set();continue
    text=re.sub(r"/\*.*?\*/","",text,flags=re.S);graph[path]={t for t in(resolve(path,m) for m in pattern.findall(text)) if t};todo+=graph[path]-graph.keys()
def parts(g):
    index={};low={};on=set();stack=[];out=[];n=0
    for root in g:
        if root in index: continue
        work=[(root,iter(g[root]))];index[root]=low[root]=n;n+=1;stack.append(root);on.add(root)
        while work:
            v,it=work[-1]
            for w in it:
                if w not in g: continue
                if w not in index: index[w]=low[w]=n;n+=1;stack.append(w);on.add(w);work.append((w,iter(g[w])));break
                if w in on: low[v]=min(low[v],index[w])
            else:
                work.pop()
                if work: low[work[-1][0]]=min(low[work[-1][0]],low[v])
                if low[v]==index[v]:
                    part=[]
                    while True:
                        w=stack.pop();on.discard(w);part.append(w)
                        if w==v: break
                    out.append(part)
    return out
def reach(g,v):
    seen={v};s=[v]
    while s:
        for w in g[s.pop()]:
            if w not in seen: seen.add(w);s.append(w)
    return seen
short=lambda p:p.replace("🧰️framework/🛍️products/🦑️repo/🔨️modules/","").replace("🧰️framework/🔨️modules/","")
ps=sorted(parts(graph),key=len,reverse=True);print("files",len(graph),"imports",sum(map(len,graph.values())));print("largest strongly connected parts",[len(p) for p in ps[:8]])
knot=set(ps[0]);one=next(iter(knot));size=len(reach(graph,one));up=collections.defaultdict(set)
for a,bs in graph.items():
    for b in bs: up[b].add(a)
into=reach(up,one) if one in up else set();print("closure of a file in the largest part",size,"; files that load it",len(into))
for name,count in collections.Counter("/".join(short(p).split("/")[:3]) for p in knot).most_common(14): print("  in the part",count,name)
inner=[(a,b) for a in knot for b in graph[a] if b in knot];print("imports inside the largest part",len(inner))
best=[]
for a,b in inner:
    graph[a].discard(b);rest=reach(graph,b);
    if a not in rest or True:
        sub={v:graph[v]&knot for v in knot};big=sorted((len(p) for p in parts(sub)),reverse=True)[0];best.append((big,len(reach(graph,a)),a,b))
    graph[a].add(b)
best.sort()
for big,left,a,b in best[:int(sys.argv[1]) if len(sys.argv)>1 else 25]: print(f"part {big:5d} closure of the importer {left:5d}  {short(a)} -> {short(b)}")

#!/usr/bin/env python3
"""✂️ Which few imports, taken out one after the other, make the closures of the library small (greedy). Reads the sources below library, process and the other modules they import (static, type-only, re-export and literal dynamic imports, as the compiler follows them), finds the strongly connected parts and says for each candidate edge how much smaller the closures get without it. Reads only; run from the repository root. Usage: import-knot-cuts.py [cuts, default 6] [candidates per round, default 60]"""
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

ids={p:i for i,p in enumerate(graph)};library=[p for p in start if p.startswith(tops[:2]) and ".test." not in p and "🧪️tests" not in p]
def sizes(g):
    comp={};mask=[]
    for part in parts(g):
        k=len(mask);m=0
        for p in part: comp[p]=k;m|=1<<ids[p]
        for p in part:
            for w in g[p]:
                if w in comp and comp[w]!=k: m|=mask[comp[w]]
        mask.append(m)
    count=[bin(m).count("1") for m in mask];return [count[comp[p]] for p in library]
def show(s): s=sorted(s);return f"over 2,500 files: {sum(x>2500 for x in s)}, over 1,000: {sum(x>1000 for x in s)}, median {s[len(s)//2]}, 90th {s[len(s)*9//10]}, highest {s[-1]}"
print("library and process sources",len(library),"|",show(sizes(graph)),flush=True)
bulk=collections.Counter("/".join(short(p).split("/")[:4]) for p in max((reach(graph,p) for p in library[:400]),key=len));print("what a big closure holds:");[print("  ",n,k) for k,n in bulk.most_common(16)]
for step in range(int(sys.argv[1]) if len(sys.argv)>1 else 6):
    big=set(max(parts(graph),key=len));inner=[(a,b) for a in big for b in graph[a]];scored=[]
    for a,b in inner:
        graph[a].discard(b);scored.append((len(reach(graph,a)),a,b));graph[a].add(b)
    scored.sort();tried=[]
    for left,a,b in scored[:int(sys.argv[2]) if len(sys.argv)>2 else 60]:
        graph[a].discard(b);s=sizes(graph);tried.append((sum(s),a,b,show(s)));graph[a].add(b)
    total,a,b,text=min(tried);graph[a].discard(b);print(f"cut {step+1}: {short(a)} -> {short(b)}\n     {text}",flush=True)

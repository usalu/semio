#!/usr/bin/env python3
"""🪡 Whether a few cut imports bring what is really checked below the small booking: takes the landings of the last days (their rollback folders), counts what the changed scripts of each landing load together and singly, then cuts greedily for exactly these. Reads only; run from the repository root: import-knot-typical.py [cuts, default 12] [source files that count as small, default 520] [first day of December, default 23]"""
import collections,glob,json,os,re,statistics,sys
sys.argv=[sys.argv[0],*sys.argv[1:]];cuts,small,first=(int(sys.argv[i]) if len(sys.argv)>i else d for i,d in((1,12),(2,520),(3,23)))
source=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"import-knot-cuts.py")).read().split("ids={p:i")[0]
exec(compile(source,"import-knot-cuts.py","exec"))
units={}
for d in glob.glob(os.path.expanduser("~/.local/share/semio/*rollback-2026-12-*")):
    if int(re.search(r"rollback-2026-12-(\d+)",d)[1])<first: continue
    files=set()
    for a,_,fs in os.walk(d):
        for f in fs:
            p=os.path.join(a,f)
            if f.endswith((".ts",".tsx")) and not f.startswith("._") and "🧰️framework" in p: files.add(p[p.index("🧰️framework"):])
    record=os.path.join(d,"rollback.json")
    if os.path.isfile(record): files|={m for m in re.findall(r'"(🧰️framework/[^"]+\.tsx?)"',open(record,encoding="utf8").read())}
    files={f for f in files if f in graph and f.startswith(tops)}
    if files: units[os.path.basename(d)]=files
wanted=set().union(*units.values());live=set()
for p in wanted: live|=reach(graph,p)
graph={p:graph[p]&live for p in live};ids={p:i for i,p in enumerate(graph)};singles=sorted(wanted);code=[p for p in singles if "🧪️tests" not in p and ".test." not in p]
def masks(g):
    comp={};mask=[]
    for part in parts(g):
        k=len(mask);m=0
        for p in part: comp[p]=k;m|=1<<ids[p]
        for p in part:
            for w in g[p]:
                if w in comp and comp[w]!=k: m|=mask[comp[w]]
        mask.append(m)
    return lambda p:mask[comp[p]]
def measure(g):
    of=masks(g);whole=[]
    for files in units.values():
        m=0
        for p in files: m|=of(p)
        whole.append(bin(m).count("1"))
    return whole,[bin(of(p)).count("1") for p in singles],[bin(of(p)).count("1") for p in code]
def line(r):
    whole,one,own=r;say=lambda x:f"{sum(v<=small for v in x)} of {len(x)} small, median {int(statistics.median(x))}, over 2,500: {sum(v>2500 for v in x)}"
    return f"landings: {say(whole)} | their files singly: {say(one)} | without tests: {say(own)}"
now=measure(graph);print("landings",len(units),"different scripts",len(singles),"| small means at most",small,"source files");print("today |",line(now),flush=True)
print("landings by what they load:",dict(sorted(collections.Counter(min(4000,v//250*250) for v in now[0]).items())))
def kind(a,b):
    text=open(a,errors="ignore").read();name=[m for m in re.finditer(r'''(import|export)?\s*(type\b)?[^;]{0,1500}?["'](\.{1,2}/[^"'\n]+)["']''',text) if resolve(a,m[3])==b];tail=[re.search(r"import\s*\(\s*$",text[:m.start(3)-1]) is not None for m in name]
    return "lazy" if tail and all(tail) else "at the top"
score=lambda r:sum(min(v,3000) for v in r[0])-1500*sum(v<=small for v in r[0])
for step in range(cuts):
    ranked=sorted(parts(graph),key=len,reverse=True);knot=set(ranked[0]);inner=[(a,b) for a in knot for b in graph[a] if b in knot];found=[]
    for a,b in inner:
        graph[a].discard(b);sub={v:graph[v]&knot for v in knot};found.append((max(len(p) for p in parts(sub)),a,b));graph[a].add(b)
    found.sort();pick=[(a,b) for _,a,b in found[:30]];full=reach(graph,next(iter(knot)));loss=[]
    for a in knot:
        for b in graph[a]-knot:
            others=[o for o in knot if o!=a and b in graph[o]]
            if others: continue
            graph[a].discard(b);loss.append((len(reach(graph,a)),a,b));graph[a].add(b)
    loss.sort();pick+=[(a,b) for _,a,b in loss[:20]];tried=[]
    for a,b in pick:
        graph[a].discard(b);r=measure(graph);tried.append((score(r),a,b,r));graph[a].add(b)
    _,a,b,r=min(tried,key=lambda x:x[:3]);graph[a].discard(b);print(f"cut {step+1} ({kind(a,b)}; circle {len(knot)}): {short(a)} -> {short(b)}\n     {line(r)}",flush=True)

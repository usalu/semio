#!/usr/bin/env python3
"""🚪 Which few files, once they are reached only through a small typed door instead of being imported, bring what is really checked below the small booking: like `import-knot-typical.py`, but each step takes ALL imports of one file away and says how many files import it. Reads only; run from the repository root: import-knot-doors.py [doors, default 12] [source files that count as small, default 520] [first day of December, default 23]"""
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
steps=((520,512),(760,700),(1250,1050),(2500,1800))
book=lambda v:next((m for n,m in steps if v<=n),3192)
now=measure(graph);print("landings",len(units),"different scripts",len(singles),"| small means at most",small,"source files");print("today |",line(now),"| booked per landing",round(sum(map(book,now[0]))/len(now[0])),flush=True)
print("landings by what they load:",dict(sorted(collections.Counter(min(4000,v//250*250) for v in now[0]).items())))
def kind(a,b):
    text=open(a,errors="ignore").read();name=[m for m in re.finditer(r'''(import|export)?\s*(type\b)?[^;]{0,1500}?["'](\.{1,2}/[^"'\n]+)["']''',text) if resolve(a,m[3])==b];tail=[re.search(r"import\s*\(\s*$",text[:m.start(3)-1]) is not None for m in name]
    return "lazy" if tail and all(tail) else "at the top"
score=lambda r:sum(book(v)+min(v,3000)/100 for v in r[0])
up=collections.defaultdict(set)
for a,bs in graph.items():
    for b in bs: up[b].add(a)
closed=set()
for step in range(cuts):
    size={};mask=masks(graph)
    for p in graph: size[p]=bin(mask(p)).count("1")
    heavy=[p for p in graph if size[p]>small and p not in closed and up[p]];tried=[]
    heavy.sort(key=lambda p:-len(up[p])*1.0 if size[p]>2500 else -len(up[p])*0.3)
    knot=set(max(parts(graph),key=len));pick=list(dict.fromkeys([p for p in heavy if p in knot][:140]+heavy[:140]))
    for x in pick:
        cut=[a for a in up[x] if x in graph[a]]
        for a in cut: graph[a].discard(x)
        r=measure(graph);tried.append((score(r),x,len(cut),r))
        for a in cut: graph[a].add(x)
    _,x,n,r=min(tried,key=lambda t:t[:2])
    for a in up[x]: graph[a].discard(x)
    closed.add(x);print("   booked per landing on average",round(sum(map(book,r[0]))/len(r[0])),"MB, at most",{k:sum(v<=k for v in r[0]) for k in(520,760,1250,2500)});print(f"door {step+1} (circle {len(knot)}, imported by {n} files, itself loads {size[x]}): {short(x)}\n     {line(r)}",flush=True)

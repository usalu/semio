import json,re,collections,sys
ev=json.load(open("open-trace.json"))
src=open("../v19/buckets.py").read(); ns={}
exec("import re\n"+src[src.index("def demangle(n):"):src.index("cache={}")],ns); dm=ns["demangle"]
prof={}
for e in ev:
    if e.get("name") not in ("Profile","ProfileChunk"): continue
    p=prof.setdefault((e["pid"],e["id"]),{"n":{},"s":[],"at":0}); d=e["args"]["data"]
    if e["name"]=="Profile": p["at"]=d["startTime"]
    cp=d.get("cpuProfile",{})
    for n in cp.get("nodes",[]): p["n"][n["id"]]=(n["callFrame"].get("functionName",""),n.get("parent"))
    for i,s in enumerate(cp.get("samples",[])): p["at"]+=d["timeDeltas"][i]; p["s"].append((p["at"],s,d["timeDeltas"][i]/1000))
rest={"(idle)","(program)","(root)"}
g=max(prof.values(),key=lambda p:sum(ms for _,i,ms in p["s"] if p["n"].get(i,("",0))[0] not in rest))
end=max(t for t,i,_ in g["s"] if g["n"].get(i,("",0))[0] not in rest)
cache={}
def stack(i):
    if i not in cache:
        o=[];j=i
        while j in g["n"]: o.append(dm(g["n"][j][0])); j=g["n"][j][1]
        cache[i]=o
    return cache[i]
# the spin: 8 s to 28 s before the last busy sample
win=[(i,ms) for t,i,ms in g["s"] if end-28e6<=t<=end-6e6]
def short(f):
    p=[x for x in f.split("::") if x and not x.startswith("semio_hub")]
    return "::".join(p)[-170:]
self_=collections.Counter(); inc=collections.Counter(); tot=0
for i,ms in win:
    st=stack(i)
    if not st or st[0] in rest: continue
    tot+=ms; self_[short(st[0])]+=ms
    for f in set(map(short,st)): inc[f]+=ms
print("window busy",round(tot))
print("== self")
for f,v in self_.most_common(14): print(f"{100*v/tot:5.1f}% {f}")
keys=re.compile(r"retire|hydrat|step_|close|admit|drive|fold|archive|replacement|member",re.I)
print("== inclusive (retire/hydrate/drive)")
for f,v in [(f,v) for f,v in inc.most_common() if keys.search(f) and v<0.999*tot][:28]: print(f"{100*v/tot:5.1f}% {f}")
chains=collections.Counter()
for i,ms in win:
    st=stack(i)
    k=[j for j,f in enumerate(st) if re.search(r"step_retire_history|drive_hydration_retirement|retirement_box_close_step|step_retire",f)]
    if k: chains[" < ".join(short(x)[-60:] for x in st[:k[0]+1][-7:])]+=ms
print("== stacks under the retirement")
for c,v in chains.most_common(8): print(f"{100*v/tot:5.1f}% {c}")
raw=collections.Counter(); 
def rs(i):
    o=[];j=i
    while j in g["n"]: o.append(g["n"][j][0]); j=g["n"][j][1]
    return o
tot2=0
for i,ms in win:
    o=rs(i)
    if not o or o[0] in rest: continue
    tot2+=ms
    for f in {x for x in o if "ErasedSnapshotRetirement" in x and "close_step" in x}: raw[f]+=ms
    for f in {x for x in o if "HistoryFold" in x and "Retire" in x}: raw["* "+f]+=ms
print("== close_step instantiations, raw names")
for f,v in raw.most_common(4): print(f"{100*v/tot2:5.1f}% {f[:900]}")

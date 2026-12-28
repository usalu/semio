import tomllib,os,sys,pickle
from collections import defaultdict,Counter
R="/Users/ueli/Documents/semio/"
crates={}
for m in open("manifests.txt",encoding="utf8"):
    m=m.rstrip("\n")
    try: d=tomllib.load(open(R+m,"rb"))
    except Exception: continue
    if "package" not in d: continue
    folder=os.path.dirname(m)
    deps=set()
    def take(t):
        for k in("dependencies","build-dependencies"):
            for n,v in t.get(k,{}).items(): deps.add(v.get("package",n) if isinstance(v,dict) else n)
    take(d)
    for t in d.get("target",{}).values(): take(t)
    lib=d.get("lib",{}).get("path","src/lib.rs"); src=os.path.dirname(os.path.normpath(os.path.join(folder,lib)))
    crates[d["package"]["name"]]=dict(folder=folder,src=src,deps=deps,proc=d.get("lib",{}).get("proc-macro",False))
names=set(crates); rev=defaultdict(set)
for n,c in crates.items():
    c["deps"]&=names
    for d in c["deps"]: rev[d].add(n)
def closure(n):
    seen={n}; st=[n]
    while st:
        for r in rev[st.pop()]:
            if r not in seen: seen.add(r); st.append(r)
    return seen
size={n:len(closure(n)) for n in names}
bysrc=defaultdict(list)
for n,c in crates.items(): bysrc[c["src"]].append(n)
def owner(p):
    d=os.path.dirname(p)
    while d:
        if d in bysrc: return bysrc[d][0]
        d=os.path.dirname(d)
hits=defaultdict(set); com=None; test=0
for l in open("log.txt",encoding="utf8"):
    l=l.rstrip("\n")
    if l.startswith("@"): com=l; continue
    if not l: continue
    if "🧪️tests" in l: test+=1; continue
    o=owner(l)
    if o: hits[o].add(com)
pickle.dump((crates,dict(rev),size,{k:len(v) for k,v in hits.items()}),open("g.pkl","wb"))
print("crates",len(names),"edited",len(hits),"commits",len({c for v in hits.values() for c in v}))
w=[(size[n],len(h),n) for n,h in hits.items()]
ev=sorted(s for s,h,n in w for _ in range(h)); print("edits",len(ev),"median",ev[len(ev)//2],"p75",ev[len(ev)*3//4],"p90",ev[len(ev)*9//10],"mean",sum(ev)/len(ev))
tot=sum(s*h for s,h,n in w); acc=0
print("rebuild load total",tot)
for s,h,n in sorted(w,key=lambda x:-x[0]*x[1])[:45]:
    acc+=s*h; print(f"{s:5d} x{h:2d} {100*acc/tot:5.1f}%  {n}  direct={len(rev[n])}")

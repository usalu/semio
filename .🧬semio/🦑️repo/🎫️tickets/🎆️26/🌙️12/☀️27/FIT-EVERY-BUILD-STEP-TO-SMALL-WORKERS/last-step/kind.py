import sys,re,collections
S=sys.argv[1];suf=re.compile(r"Cs[0-9A-Za-z]+_\d+[a-z0-9_]+$")
def load(n):
    r={}
    for l in open(f"{S}/big/{n}.txt"):
        a,b=l.split(" ",1);r[suf.sub("",b.strip())]=r.get(suf.sub("",b.strip()),0)+int(a)
    return r
M,V,B=load("media"),load("video"),load("binary")
print("sums",[round(sum(x.values())/1e6,2) for x in(M,V,B)],"functions",len(M),len(V),len(B))
own=re.compile(r"semio_hub_stdio|semio_s_artifact|StdioMediaApps|[Mm]p3|[Ww]av")
k=collections.Counter();heads=collections.Counter()
for n,s in M.items():
    kind="names own types (media, mp3, wav)" if own.search(n) else "framework alone"
    k[kind]+=s
    if n in V:k[kind+", also in video by the same name"]+=s
    if n in B:k[kind+", also in binary by the same name"]+=s
for a,s in k.items():print(round(s/1e6,2),a)
# crate that defines the function: first crate identifier
idn=re.compile(r"Cs[0-9A-Za-z]+_(\d+)")
def first(n):
    m=idn.search(n)
    if not m:return "?"
    L=int(m[1]);return n[m.end():].lstrip("_")[:L] if n[m.end():m.end()+1]=="_" else n[m.end():m.end()+L]
def crates(n):
    out=[]
    for m in idn.finditer(n):
        L=int(m[1]);t=n[m.end():];t=t[1:] if t[:1]=="_" else t;out.append(t[:L])
    return out
for n,s in M.items():
    c=[x for x in crates(n) if x not in("core","alloc","std","hashbrown")];heads[c[0] if c else "std only"]+=s
print("by first crate named that is not std:")
for c,s in heads.most_common(25):print(round(s/1e6,2),c)
for what,test in(("Mp3Editor/Viewer",r"[Mm]p3"),("Wav",r"[Ww]av"),("StdioMediaApps",r"StdioMediaApps")):print(what,round(sum(s for n,s in M.items() if re.search(test,n))/1e6,2))

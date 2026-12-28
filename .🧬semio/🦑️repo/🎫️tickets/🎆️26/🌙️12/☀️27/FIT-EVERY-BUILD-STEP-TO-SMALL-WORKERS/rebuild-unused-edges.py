import pickle,os,re,tomllib,json
from collections import Counter,defaultdict
from concurrent.futures import ThreadPoolExecutor
R="/Users/ueli/Documents/semio/"
crates,rev,size,hits=pickle.load(open("g.pkl","rb"))
D=sorted(rev["semio-plugin"]); cache={}
modre=re.compile(r'((?:\s*#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(?:r#)?(\w+)\s*(;|\{)')
pathre=re.compile(r'path\s*=\s*"([^"]+)"'); incre=re.compile(r'include!\s*\(\s*"([^"]+)"')
def load(f):
    if f not in cache:
        try: cache[f]=open(R+f,encoding="utf8").read()
        except OSError: cache[f]=None
    return cache[f]
def walk(n):
    c=crates[n]; d=tomllib.load(open(R+c["folder"]+"/Cargo.toml","rb"))
    root=os.path.normpath(os.path.join(c["folder"],d.get("lib",{}).get("path","src/lib.rs")))
    st=[root]; seen=set(); found=False; miss=0; ext=set()
    while st:
        f=st.pop()
        if f in seen: continue
        seen.add(f); s=load(f)
        if s is None: miss+=1; continue
        body=re.sub(r'//[^\n]*','',s)
        if re.search(r'\bsemio_plugin\b(?!_)',body): found=True
        here=os.path.dirname(f)
        for p in re.findall(r'path\s*=\s*"([^"]+\.rs)"',body)+incre.findall(body):
            st.append(os.path.normpath(os.path.join(here,p)))
        for a,m,e in modre.findall(body):
            if e==";" and "path" not in a:
                for q in(f"{m}.rs",f"{m}/mod.rs"):
                    if os.path.exists(R+os.path.join(here,q)): st.append(os.path.join(here,q))
        ext|=set(re.findall(r'\b(semio_\w+)\s*::',body))
    opt=d["dependencies"].get("semio-plugin") if "dependencies" in d else None
    return n,found,len(seen),miss,ext,isinstance(opt,dict) and bool(opt.get("optional")),any("semio-plugin/" in x or "dep:semio-plugin"==x for v in d.get("features",{}).values() for x in v)
with ThreadPoolExecutor(8) as p: res=list(p.map(walk,D,chunksize=16))
un=[r for r in res if not r[1]]
print("dependants",len(res),"never named",len(un),"of these with unresolved files",sum(r[3]>0 for r in un),"feature forwarding",sum(r[6] for r in un),"optional",sum(r[5] for r in un))
pickle.dump(res,open("t.pkl","wb"))
U={r[0] for r in un if r[3]==0}
def clo(start,cut):
    seen=set(start); st=list(start)
    while st:
        d=st.pop()
        for r in rev.get(d,()):
            if r not in seen and not cut(r,d): seen.add(r); st.append(r)
    return seen
def stat(cut):
    ev=[]
    for n,h in hits.items():
        s=len(clo([n],cut)); ev+=[s]*h
    ev.sort(); return dict(mean=round(sum(ev)/len(ev)),median=ev[len(ev)//2],p75=ev[len(ev)*3//4],p90=ev[len(ev)*9//10])
print("now",stat(lambda a,b:False)); cut=lambda a,b:b=="semio-plugin" and a in U; print("without unused edges",stat(cut))
print("semio-plugin dependants",len(clo(["semio-plugin"],lambda a,b:False)),"->",len(clo(["semio-plugin"],cut)))
import random; random.seed(1)
for n in random.sample(sorted(U),6): print(n,crates[n]["folder"][-100:])

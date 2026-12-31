"""🔐️ Names every Cargo.lock of the product that a build with --locked refuses, without starting Cargo: a crate reachable from the workspace's members declares a dependency that its lock entry lacks. Dependencies of other workspaces' crates count without their test-only ones. With --mend=<stage folder> the missing edges are written into that stage when the wanted crate stands in the lock exactly once; the rest is named. Reads live, or --stage=<folder> over live. Not judged: optional dependencies (they stand in a lock only when a feature asks for them), versions, features, sources, edges too many. Usage, from the checkout root: python3 -I locks-that-refuse.py [--stage=<folder>] [--mend=<folder>] [--by-lock=<table: lock, edges, of them crates not in it, names>]"""
import collections,glob,hashlib,json,os,re,subprocess,sys
arg=lambda n:next((a.split("=",1)[1].rstrip("/") for a in sys.argv if a.startswith(f"--{n}=")),None);S,M=arg("stage"),arg("mend")
new={}
if S:
    for d,_,F in os.walk(S+"/tree"):
        for f in F:
            if f in("Cargo.toml","Cargo.lock"):new[os.path.relpath(d+"/"+f,S+"/tree")]=d+"/"+f
def read(p):return open(new.get(p,p),encoding="utf8").read()
files=[p for p in subprocess.run(["git","ls-files","-z","--","*Cargo.toml","*Cargo.lock"],capture_output=True,text=True).stdout.split("\0") if p and not p.startswith(".🧬semio/")]
files=sorted({p for p in files if os.path.isfile(p)}|set(new));norm=lambda *a:os.path.normpath(os.path.join(*a))
split=lambda t:list(zip(*[iter(re.split(r"(?m)^\s*\[{1,2}([^\[\]]+)\]{1,2}[ \t]*(?:#.*)?$",re.sub(r"(?m)^\s*#.*$","",t))[1:])]*2))
pkg=lambda s,k:(re.search(r'package\s*=\s*"([^"]+)"',s) or [0,k])[1]
crates={};table={}
def deps(sec,want):
    for h,b in sec:
        g=re.match(want+r"$",h)
        if g:
            dev=(g[1] or "")=="dev-"
            for l in re.split(r"\n(?=\s*[\"\w])",b):
                x=re.match(r'\s*"?([\w-]+)"?(\s*\.\s*workspace)?\s*=\s*(.+)',l,re.S)
                if x:yield x[1],bool(x[2]) or bool(re.search(r"workspace\s*=\s*true",x[3])),x[3],dev,bool(re.search(r"optional\s*=\s*true",x[3]))
        g=re.match(want+r'\."?([\w-]+)"?$',h)
        if g:yield g[2],bool(re.search(r"(?m)^\s*workspace\s*=\s*true",b)),b,(g[1] or "")=="dev-",bool(re.search(r"optional\s*=\s*true",b))
roots={}
for p in files:
    if not p.endswith("Cargo.toml"):continue
    s=split(read(p));d=os.path.dirname(p) or ".";heads=[h for h,_ in s]
    if any(h.startswith("workspace") for h in heads):
        table[d]={n:pkg(v,n) for n,_,v,_,_ in deps([(h.replace("workspace.","",1),b) for h,b in s if h.startswith("workspace.dep")],r"(dev-|build-)?dependencies")};m=next((re.search(r"members\s*=\s*\[(.*?)\]",b,re.S) for h,b in s if h=="workspace"),None);roots[d]=re.findall(r'"([^"]+)"',m[1]) if m else []
    P=next((b for h,b in s if h=="package"),None)
    if P is None:continue
    n=re.search(r'(?m)^\s*name\s*=\s*"([^"]+)"',P)
    if n:w=re.search(r'(?m)^\s*workspace\s*=\s*"([^"]+)"',P);crates.setdefault(n[1],[]).append((d,norm(d,w[1]) if w else None,list(deps(s,r"(?:target\..*\.)?(dev-|build-)?dependencies"))))
def home(d,w):
    while w is None:
        if d in table:return d
        if d in(".",""):return None
        d=os.path.dirname(d) or "."
    return w
bad=collections.OrderedDict();good=0;mend={}
for p in files:
    if not p.endswith("Cargo.lock"):continue
    W=os.path.dirname(p) or ".";t=read(p);blocks={}
    for b in t.split("\n[[package]]\n")[1:]:
        n=re.match(r'name = "([^"]+)"',b)[1]
        if "\nsource = " not in b:blocks[n]=set(re.findall(r'^ "([^" ]+)',b,re.M))
    all_=collections.Counter(re.findall(r'(?m)^name = "([^"]+)"',t));lack=[]
    for n,have in blocks.items():
        c=crates.get(n)
        if not c:continue
        d,w,o=c[0] if len(c)==1 else next((x for x in c if home(x[0],x[1])==W),(None,None,[]));h=home(d,w) if d else None
        for k,inh,v,dev,opt in o:
            q=table.get(h,{}).get(k,k) if inh else pkg(v,k)
            if opt or (dev and h!=W) or q in have or q==n and dev:continue
            lack.append((n,q,opt,all_[q]))
    if lack:bad[p]=lack
    else:good+=1
why=collections.defaultdict(list)
for p,l in bad.items():
    for x in l:why[x[0],x[1],x[2],x[3]==1].append(p)
print(len(crates),"crates,",good,"locks fit,",len(bad),"refuse")
for (n,q,o,one),ps in sorted(why.items(),key=lambda x:-len(x[1])):print(len(ps),n,"->",q,"" if not o else "(optional)","" if one else "(crate not in the lock, or twice)","+hub" if "🌎️hub/Cargo.lock" in ps else "",ps[0][-60:])
only=[p for p,l in bad.items() if all(x[3]==1 for x in l)];print(len(only),"of the refusing locks lack edges alone; the others lack crates")
if arg("by-lock"):open(arg("by-lock"),"w").write("\n".join(f"{p}\t{len(l)}\t{sum(x[3]!=1 for x in l)}\t"+", ".join(sorted({x[1] for x in l})) for p,l in sorted(bad.items()))+"\n")
if M:
    J=json.load(open(M+"/stage.json"));key=lambda l:l.strip().strip('",').split(" ")
    for p,l in bad.items():
        if any(x[3]!=1 for x in l):print("NOT MENDED",p[-70:],[x[1] for x in l if x[3]!=1][:4]);continue
        t=read(p)
        for n in {x[0] for x in l}:
            w=[x[1] for x in l if x[0]==n];i=t.index(f'\n[[package]]\nname = "{n}"\n')+1;e=t.find("\n[[package]]",i);e=len(t) if e<0 else e;b=t[i:e];g=re.search(r"dependencies = \[\n(.*?)\n\]",b,re.S)
            old=g[1].split("\n") if g else [];z="dependencies = [\n"+"\n".join(sorted({*old,*(f' "{x}",' for x in w)},key=key))+"\n]"
            assert old==sorted(old,key=key),(p,n);t=t[:i]+(b.replace(g[0],z) if g else b.rstrip("\n")+"\n"+z+"\n")+t[e:]
        q=f"{M}/tree/{p}";os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"w").write(t);J["bases"].setdefault(p,hashlib.sha256(open(p,"rb").read()).hexdigest())
    json.dump(J,open(M+"/stage.json","w"),ensure_ascii=False,indent=1);print("written into",M)

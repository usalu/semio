"""📦️ Lays the smallest folder in which one workspace member can be checked elsewhere with `cargo carried`: the workspace's manifest and lock, the manifest and target roots of every member, and for the asked crates and all their path dependencies every source the crate mounts (rust-names.py follows mod and #[path], nested ones too) and what it includes, plus everything beside the manifest. Every small table beside a source comes along (derive macros read them by name, as MutationLeaf does). The two files that mark the repository's root always come along (without them a macro climbs into the checkout around the folder). Copies live's bytes into a NEW folder (block-sharing copies), starts no compiler. Writes the list of the crates beside the folder (.crates.txt). Names what it could not find.
Usage: python3 -I crate-folder.py <workspace folder> <crate[,crate]> <new folder> [--stage=<name>: the stage's texts lie over live's] [--tests: the asked crates' test-only dependencies come whole, too] [--with=<folder,…>: these folders come whole, for files a test reads while it runs]"""
import collections,glob,json,os,re,shutil,subprocess,sys
STAGE=next((a[8:] for a in sys.argv if a.startswith("--stage=")),None);TESTS="--tests" in sys.argv;WITH=[x.rstrip("/") for a in sys.argv if a.startswith("--with=") for x in a[7:].split(",")];sys.argv=[a for a in sys.argv if not a.startswith(("--stage=","--with=")) and a!="--tests"]
R="/Users/ueli/Documents/semio/";W,C,OUT=sys.argv[1].rstrip("/"),sys.argv[2].split(","),sys.argv[3];assert not os.path.exists(OUT) and not os.path.realpath(OUT).startswith(R);os.chdir(R);norm=lambda *a:os.path.normpath(os.path.join(*a));files=set();gone=collections.Counter()
base=os.path.expanduser("~/.local/share/semio/")+STAGE if STAGE else None;J=json.load(open(base+"/stage.json",encoding="utf8")) if STAGE else {"bases":{},"deletes":[]};NEW={q for q in J["bases"] if os.path.isfile(f"{base}/tree/{q}")};DEL=set(J.get("deletes") or [])
src=lambda q:f"{base}/tree/{norm(q)}" if norm(q) in NEW else q
isf=lambda q:norm(q) in NEW or norm(q) not in DEL and os.path.isfile(q)
read=lambda p:open(src(p),encoding="utf8").read()
def deps(m):
    t=re.sub(r"(?m)^\s*#.*$","",read(m));d=os.path.dirname(m);S=re.split(r"(?m)^\s*\[(.+?)\]\s*$",t);out={};inherit=set()
    for h,b in zip(S[1::2],S[2::2]):
        h=h.strip("[] ")
        if re.search(r"(^|\.)(dependencies|dev-dependencies|build-dependencies)$",h):
            for k,v in re.findall(r'(?m)^\s*"?([\w-]+)"?\s*=\s*(\{.*?\}|"[^"]*")',b,re.S):
                p=re.search(r'\bpath\s*=\s*"([^"]+)"',v)
                if p:out[k]=norm(d,p[1])
                elif re.search(r"workspace\s*=\s*true",v):inherit.add(k)
            inherit|=set(re.findall(r"(?m)^\s*([\w-]+)\.workspace\s*=\s*true",b))
        else:
            g=re.match(r'(.*\.)?(?:dev-|build-)?dependencies\."?([\w-]+)"?$',h)
            if g:
                p=re.search(r'(?m)^\s*path\s*=\s*"([^"]+)"',b)
                if p:out[g[2]]=norm(d,p[1])
                elif re.search(r"(?m)^\s*workspace\s*=\s*true",b):inherit.add(g[2])
        if re.match(r"patch\.",h):
            for p in re.findall(r'path\s*=\s*"([^"]+)"',b):out["patch:"+p]=norm(d,p)
    return out,inherit
root=norm(W,"Cargo.toml");t=read(root);M=re.search(r"(?m)^members\s*=\s*\[(.*?)\]",t,re.S);members=[]
for x in re.findall(r'"([^"]+)"',M[1] if M else ""):members+=[os.path.relpath(q) for q in glob.glob(norm(W,x))] if "*" in x else [norm(W,x)]
if not M and "[package]" in t:members.append(W if W!="." else "")
name=lambda d:(re.search(r'(?m)^name\s*=\s*"([^"]+)"',read(d+"/Cargo.toml")) or [0,"?"])[1]
def workspace(d):
    m=re.search(r'(?m)^workspace\s*=\s*"([^"]+)"',read(d+"/Cargo.toml"))
    if m:return norm(d,m[1])
    while d:
        if isf(d+"/Cargo.toml") and "[workspace]" in read(d+"/Cargo.toml"):return d
        d=os.path.dirname(d)
files|={root,norm(W,"Cargo.lock")};files|={norm(W,x) for x in("rust-toolchain.toml",".cargo/config.toml") if isf(W+"/"+x)}
for x in("rust-toolchain.toml",".cargo/config.toml","Cargo.toml"):
    if isf(x):files.add(x)
def test_only(d):
    S=re.split(r"(?m)^\s*\[(.+?)\]\s*$",read(d+"/Cargo.toml"));use={True:set(),False:set()}
    for h,b in zip(S[1::2],S[2::2]):
        g=re.match(r'(?:target\..*\.)?(dev-)?(?:build-)?dependencies(?:\."?([\w-]+)"?)?$',h.strip("[] "))
        if g:use[bool(g[1])]|={g[2]} if g[2] else set(re.findall(r'(?m)^\s*"?([\w-]+)"?(?:\.workspace)?\s*=',b))
    return use[True]-use[False]
seen=set();todo=[d for d in members if name(d) in C];assert len(todo)==len(C),("not a member",set(C)-{name(d) for d in todo},"twice",[d for d in todo if todo.count(d)>1]);light=set(members)
wd={}
while todo or light:
    whole=bool(todo);d=todo.pop() if whole else light.pop()
    m=d+"/Cargo.toml"
    if not isf(m):gone[m]+=1;continue
    if (d,"m") not in wd:
        wd[d,"m"]=1;files.add(m);w=workspace(d)
        if w:files.add(w+"/Cargo.toml")
        o,inh=deps(m)
        if inh and w:
            wo,_=deps(w+"/Cargo.toml") if (w,"w") not in wd else (wd[w,"w"],0);wd[w,"w"]=wo;o.update({k:wo[k] for k in inh if k in wo})
        wd[d,"o"]=o
    if d in seen:continue
    if not whole:
        r=re.search(r'(?m)^path\s*=\s*"([^"]+\.rs)"',read(m));q=norm(d,r[1]) if r else d+"/src/lib.rs"
        if isf(q):files.add(q)
        light|={x for x in wd[d,"o"].values() if (x,"m") not in wd};continue
    seen.add(d);dev=set() if TESTS and name(d) in C else test_only(d);todo+=[x for k,x in wd[d,"o"].items() if x not in seen and k not in dev];light|={x for k,x in wd[d,"o"].items() if k in dev and (x,"m") not in wd}
    for a,b,f in os.walk(d):
        b[:]=[x for x in b if x not in("target",".cache")];files|={os.path.join(a,x) for x in f}
    files|={q for q in NEW if q.startswith(d+"/")}
print(len(seen),"crates with their dependencies",flush=True)
open(OUT.rstrip("/")+".crates.txt","w",encoding="utf8").write("\n".join(sorted(f"{name(d)}\t{d}" for d in seen))+"\n")
stack=[f for f in files if f.endswith(".rs") and any(f.startswith(d+"/") for d in seen)]
for d in seen:stack+=[norm(d,x) for x in re.findall(r'(?m)^\s*(?:path|build)\s*=\s*"([^"]+\.rs)"',read(d+"/Cargo.toml"))]
import importlib.util as iu
z=iu.spec_from_file_location("rust_names",os.path.dirname(os.path.abspath(__file__))+"/rust-names.py");rs=iu.module_from_spec(z);z.loader.exec_module(rs);rs.load_cache();w=rs.World({q:open(src(q),encoding="utf8").read() for q in NEW if q.endswith((".rs","Cargo.toml"))})
for d in seen:
    for kind,r in w.roots(d+"/Cargo.toml"):
        for q in w.crate(d+"/Cargo.toml",kind,r)["files"]:
            if isf(q):stack.append(q)
print("modules followed by rust-names.py,",len(set(stack)),"sources",flush=True)
done=set()
for a in {os.path.dirname(q) for q in stack}:
    if os.path.isdir(a):files|={norm(a,x.name) for x in os.scandir(a) if x.is_file() and x.name.endswith((".json",".toml",".csv",".txt")) and x.stat().st_size<2**20 and norm(a,x.name) not in DEL}
    files|={q for q in NEW if os.path.dirname(q)==a and not q.endswith(".rs")}
roots=sorted(seen,key=len,reverse=True);home=lambda p:next((d for d in roots if p.startswith(d+"/")),None)
def under(r):return [os.path.join(a,x) for a,_,f in os.walk(r) for x in f if os.path.join(a,x) not in DEL]+[q for q in NEW if q.startswith(r+"/")]
mounted={}
for d in seen:
    for kind,q in w.roots(d+"/Cargo.toml"):
        for x in w.crate(d+"/Cargo.toml",kind,q)["files"]:mounted[x]=d
while stack:
    p=stack.pop()
    if p in done:continue
    done.add(p)
    if not isf(p):gone[p]+=1;continue
    files.add(p);t=read(p);d=os.path.dirname(p)
    k=mounted.get(p) or home(p)
    for x in re.findall(r'\bbindgen!\s*\(\s*\{[\s\S]{0,8192}?\bpath\s*:\s*(\[[^\]]{0,2048}\]|"[^"\n]{1,512}")',t):
        for y in re.findall(r'"([^"\n]+)"',x):
            q=norm(k or d,y)
            if os.path.isdir(q):files|=set(under(q))
            elif isf(q):files.add(q)
            else:gone[q]+=1
    for x in re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"',t):
        q=norm(d,x)
        if isf(q):files.add(q);stack+= [q] if q.endswith(".rs") else []
        else:gone[q]+=1
mf={};exec(open(os.path.dirname(os.path.abspath(__file__))+"/macro-files.py",encoding="utf8").read(),mf)
R1=sorted(q for q in done if q.endswith(".rs") and isf(q));yes,no=mf["needed"](R1,isf,read,under,lambda p:mounted.get(p) or home(p));files|=yes|{"📋️build-owners.json","📋️project.json"}
if no:print("REFUSED: a macro reads what live does not have:",*sorted(no)[:20],sep="\n  ");sys.exit(1)
files|={f for r in WITH for f in under(r) if not re.search(r"(^|/)(node_modules|\.cache|target|🤖️generated)/",f)};L=[f for f in sorted(files) if isf(f)]
import concurrent.futures,ctypes
lib=ctypes.CDLL(None,use_errno=True)
def clone(f):
    os.makedirs(os.path.join(OUT,os.path.dirname(f)),exist_ok=True)
    if lib.clonefile(src(f).encode(),os.path.join(OUT,f).encode(),0):shutil.copyfile(src(f),os.path.join(OUT,f))
with concurrent.futures.ThreadPoolExecutor(6) as pool:list(pool.map(clone,L))
print(len(seen),"crates whole,",len(L),"files,",sum(os.path.getsize(src(f)) for f in L)>>10,"KiB; not found:",len(gone),[x[-90:] for x in list(gone)[:8]])
o=lambda f:os.path.join(OUT,f);_,gap=mf["needed"](R1,lambda f:os.path.isfile(o(f)),lambda f:open(o(f),encoding="utf8").read(),lambda r:[f for f in L if f.startswith(r+"/")],lambda p:mounted.get(p) or home(p));gap|=yes-set(L)
print("macros:",len(yes),"files needed,",len(gap),"missing in the folder",sorted(gap)[:9]);sys.exit(bool(gap))

import json,hashlib,os,subprocess,sys,re,tempfile
R=os.environ.get("PRECHECK_ROOT","/Users/ueli/Documents/semio/")
L=[l.split() for l in open(sys.argv[1]).read().splitlines() if l.strip()]
dirs={q[1] for q in L if len(q)>1}
started={};ended=set()
for line in open(sys.argv[3]).read().splitlines() if len(sys.argv)>3 else []:
    m=re.search(r" (START|END) (\S+?):? ",line)
    if m and m.group(1)=="START":started[m.group(2)]=set(re.findall(r"(/Users/ueli/semio-wave-sp/\S+)",line))
    elif m:ended.add(m.group(2))
inflight=set().union(*[v for k,v in started.items() if k not in ended]) if started else set()
dirs|=inflight
sha=lambda b:hashlib.sha256(b).hexdigest()
trees={};stages={}
for s in dirs:
    try:stages[s]=json.load(open(s+"/stage.json"))
    except Exception:continue
    for r,_,fs in os.walk(s+"/tree"):
        for fn in fs:
            f=os.path.join(r,fn);trees.setdefault(sha(open(f,"rb").read()),set()).add((s,os.path.relpath(f,s+"/tree")))
running=inflight-{q[1] for q in L if len(q)>1}
by={q[0]:q[1] for q in L if len(q)>1};ids={v:k for k,v in by.items()};aft={q[1]:[x for x in (q[2].split(",") if len(q)>2 else []) if x] for q in L if len(q)>1}
def before(st):
    seen=set(running);todo=list(aft.get(st,[]))
    while todo:
        x=todo.pop()
        if x in by and by[x] not in seen:seen.add(by[x]);todo+=aft.get(by[x],[])
    return seen
sid=lambda s:ids.get(s) or s.rstrip("/").split("/semio-wave-sp/")[-1]
tmp=tempfile.mkdtemp(prefix="chainsim")
mc={}
def merge(theirs,base,ours):
    k=(sha(theirs),sha(base),sha(ours))
    if k not in mc:
        fs=[]
        for i,b in enumerate((theirs,base,ours)):
            f=os.path.join(tmp,"m%d"%i);open(f,"wb").write(b);fs.append(f)
        r=subprocess.run(["git","merge-file","-p"]+fs,capture_output=True)
        mc[k]=r.stdout if r.returncode==0 else None
    return mc[k]
def rd(f):
    return open(f,"rb").read() if os.path.exists(f) else None
anc_cache={}
def anc_of(s):
    if s not in anc_cache:anc_cache[s]=before(s)
    return anc_cache[s]
sims={}
def sim(s,p,stack=()):
    k=(s,p)
    if k in sims:return sims[k]
    sims[k]=(None,sid(s),"cycle")
    h=stages[s]["bases"].get(p);tb=rd(s+"/tree/"+p)
    if tb is None:res=(None,sid(s),"gone")
    else:
        lb=rd(R+p);anc=anc_of(s)
        pred=[o for o,op in sorted(trees.get(h,())) if op==p and o in anc and o!=s] if h else []
        if pred:
            best=None;bo=None
            for o in pred:
                r=sim(o,p)
                if r[0] is not None:best=r;bo=o;break
                if best is None:best=r
            if best[0] is None:res=best
            else:res=(merge(tb,rd(bo+"/tree/"+p),best[0]),sid(s),"conflict")
        elif h is None or lb is None:res=(tb,sid(s),"")
        elif sha(lb)==h:res=(tb,sid(s),"")
        else:
            bb=rd(s+"/base/"+h)
            if bb is None:res=(None,sid(s),"no-base")
            else:
                m=merge(tb,bb,lb);res=(m,sid(s),"conflict")
    sims[k]=res;return res
n=int(sys.argv[2]) if len(sys.argv)>2 else 25
for q in L[:n]:
    if len(q)<2:continue
    try:d=json.load(open(q[1]+"/stage.json"))
    except Exception:print(q[0],"NO STAGE");continue
    bad=[] if len(d.get("title",""))<=200 else ["title-too-long:%d"%len(d["title"])];anc=before(q[1])
    for p,h in d["bases"].items():
        lp=R+p;tp=q[1]+"/tree/"+p
        lh=sha(open(lp,"rb").read()) if os.path.exists(lp) else None
        if lh==h:continue
        if any(o in anc and op==p for o,op in trees.get(h,())):
            if not os.path.exists(tp):continue
            r=sim(q[1],p)
            if r[0] is None:bad.append("chain-%s:%s@%s"%("no-base" if r[2]=="no-base" else "conflict",p.split("/")[-2],r[1]))
            continue
        if h is None and os.path.exists(tp) and sha(open(tp,'rb').read())!=lh and lh is None:continue
        if h is None:
            if lh and os.path.exists(tp) and open(tp,"rb").read()!=open(lp,"rb").read():bad.append("new-exists:"+p.split("/")[-2])
            continue
        if lh is None:bad.append("live-gone:"+p.split("/")[-2]);continue
        bp=q[1]+"/base/"+h
        if not os.path.exists(bp):bad.append("no-base:"+p.split("/")[-2]);continue
        if not os.path.exists(tp):continue
        if merge(open(tp,"rb").read(),open(bp,"rb").read(),open(lp,"rb").read()) is None:bad.append("conflict:"+p.split("/")[-2])
    print(q[0],"OK" if not bad else bad)

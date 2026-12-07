import sys,os,shutil,subprocess,tempfile,json
P="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
core=open(P+"/🧰️scripts/precheck/conflicts_core.py").read().split("n=int(sys.argv[2])")[0]
queue,sid_,newdir=sys.argv[1:4]
sys.argv=["x",queue,"400",P+"/🗑️generated/H403/train.log"]
__file__=P+"/🧰️scripts/precheck/conflicts_core.py"
exec(compile(core,__file__,"exec"))
for s in sorted(inflight-{q[1] for q in L if len(q)>1}):
    if s in stages:
        pend={};dl=[];judge(s,stages[s],pend,dl,sid(s))
        for p,v in pend.items():cur[p]=v;own[p]=sid(s)
        for p in dl:cur[p]=None;own[p]=sid(s)
tgt=None;taint={}
for q in L:
    if len(q)<2:continue
    if q[0]==sid_:tgt=q;break
    try:d=json.load(open(q[1]+"/stage.json"))
    except Exception:continue
    pend={};dl=[];jb=judge(q[1],d,pend,dl,q[0])
    for p in d["bases"]:
        tb_=rd(q[1]+"/tree/"+p)
        if (tb_ is not None and failed.get((p,sha(tb_)))==q[0]):taint.setdefault(p,q[0])
    for p,v in pend.items():cur[p]=v;own[p]=q[0]
    for p in dl:cur[p]=None;own[p]=q[0]
old=tgt[1];d=json.load(open(old+"/stage.json"))
assert not os.path.exists(newdir)
shutil.copytree(old,newdir,symlinks=False)
nd=json.load(open(newdir+"/stage.json"))
def markers(base,theirs,ours):
    with tempfile.TemporaryDirectory() as t:
        for n,b in(("b",base),("t",theirs),("o",ours)):open(t+"/"+n,"wb").write(b)
        return subprocess.run(["git","merge-file","-p","--diff3","-L","stage","-L","base","-L","cur","/".join([t,"t"]),t+"/b",t+"/o"],capture_output=True).stdout
conf=[]
for p,h in d["bases"].items():
    tp=newdir+"/tree/"+p;tb=rd(tp);c=now(p);w=own[p]
    if p in taint:print("TAINTED-BY",taint[p],label(p))
    if tb is None:print("delete",label(p));continue
    if h is not None and c is not None and (sha(c)==h or c==tb):print("ok",label(p));continue
    if h is None and (c is None or c==tb):print("ok-add",label(p));continue
    if c is None:print("LIVE-GONE",label(p),"last",w);conf.append(p);continue
    if h is None:print("ADD-ADD",label(p),"@",w);conf.append(p);continue
    bb=rd(old+"/base/"+h) or (rd(tr[(p,h)]) if (p,h) in tr else None)
    if bb is None:print("NO-BASE",label(p),"@",w);conf.append(p);continue
    m=merge(tb,bb,c)
    ch=sha(c)
    os.makedirs(newdir+"/base",exist_ok=True)
    open(newdir+"/base/"+ch,"wb").write(c);nd["bases"][p]=ch
    if m is None:
        open(tp,"wb").write(markers(bb,tb,c));conf.append(p);print("CONFLICT",label(p),"@",w,p)
    else:
        open(tp,"wb").write(m);print("merged",label(p),"@",w)
json.dump(nd,open(newdir+"/stage.json","w"),ensure_ascii=False,indent=1)
open(newdir+".conflicts","w").write("\n".join(conf))

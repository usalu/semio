import shutil,sys,os,json,hashlib,subprocess,tempfile,copy
P="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
G=P+"/🗑️generated/RS81"
core=open(P+"/🧰️scripts/precheck/conflicts_core.py").read().split("n=int(sys.argv[2])")[0]
targets=set(sys.argv[1:]);upto=int(os.environ.get("UPTO","400"))
sys.argv=["x",P+"/🧰️scripts/H403/queue.txt","400"]
__file__=P+"/🧰️scripts/precheck/conflicts_core.py"
exec(compile(core,__file__,"exec"))
refined_merge.LAND_REFINED=False
def markers(base,theirs,ours):
    with tempfile.TemporaryDirectory() as t:
        for n,b in(("b",base),("t",theirs),("o",ours)):open(t+"/"+n,"wb").write(b)
        return subprocess.run(["git","merge-file","-p","--diff3","-L","stage","-L","base","-L","cur",t+"/t",t+"/b",t+"/o"],capture_output=True).stdout
def restage(s,sd,stid):
    ch=False
    bk='/Users/ueli/semio-wave-sp/1206/RS81/'+stid+'.old'
    if not os.path.exists(bk):shutil.copytree(s,bk,symlinks=True)
    for p,h in list(sd["bases"].items()):
        tb=rd(s+"/tree/"+p);c=now(p)
        if tb is None or h is None or c is None:
            if h is None and c is not None and tb is not None and c!=tb:print("  ADDADD",stid,p)
            elif c is None and tb is not None and h is not None:print("  LIVEGONE",stid,p)
            continue
        if sha(c)==h or c==tb:continue
        bb=rd(s+"/base/"+h)
        if bb is None and (p,h) in tr:bb=rd(tr[(p,h)])
        if bb is None:print("  NOBASE",stid,p);continue
        m=merge(tb,bb,c);tag=hashlib.md5(p.encode()).hexdigest()[:8]+"-"+sha(c)[:8]
        d=G+"/res/"+stid;os.makedirs(d,exist_ok=True)
        if m is None:
            if os.path.exists(d+"/"+tag):m=open(d+"/"+tag,"rb").read()
            else:
                open(d+"/"+tag+".conflict","wb").write(markers(bb,tb,c));open(d+"/"+tag+".path","w").write(p);print("  CONFLICT",stid,label(p),tag);continue
        open(s+"/tree/"+p,"wb").write(m);os.makedirs(s+"/base",exist_ok=True);open(s+"/base/"+sha(c),"wb").write(c);sd["bases"][p]=sha(c);ch=True
        print("  merged",stid,label(p))
    if ch:json.dump(sd,open(s+"/stage.json","w"),ensure_ascii=False,indent=1)
for s in sorted(inflight-{q[1] for q in L if len(q)>1}):
    if s in stages:
        pend={};dl=[];judge(s,stages[s],pend,dl,sid(s))
        for p,v in pend.items():cur[p]=v;own[p]=sid(s)
        for p in dl:cur[p]=None;own[p]=sid(s)
for q in landing_order(L,upto):
    if len(q)<2:continue
    d=json.load(open(q[1]+"/stage.json"))
    f0=dict(failed);pend={};dl=[];bad=judge(q[1],d,pend,dl,q[0])
    if bad and q[0] in targets:
        print(q[0],"BAD",bad[:6]);failed.clear();failed.update(f0)
        restage(q[1],d,q[0]);d=json.load(open(q[1]+"/stage.json"));pend={};dl=[];bad=judge(q[1],d,pend,dl,q[0])
    for p,v in pend.items():cur[p]=v;own[p]=q[0]
    for p in dl:cur[p]=None;own[p]=q[0]
    if q[0] in targets or bad:print(q[0],"OK" if not bad else bad[:8])

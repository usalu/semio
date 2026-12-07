import sys,os,shutil,subprocess,tempfile,json
P="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
core=open(P+"/🧰️scripts/precheck/conflicts_core.py").read().split("n=int(sys.argv[2])")[0]
queue,target,newdir=sys.argv[1:4];over=dict(a.split("=") for a in sys.argv[4:])
sys.argv=["x",queue,"300",P+"/🗑️generated/H403/train.log"]
__file__=P+"/🧰️scripts/precheck/conflicts_core.py"
src=core
exec(compile(src,__file__,"exec"))
def markers(base,theirs,ours):
    with tempfile.TemporaryDirectory() as t:
        for n,b in(("b",base),("t",theirs),("o",ours)):open(t+"/"+n,"wb").write(b)
        r=subprocess.run(["git","merge-file","-p","--diff3","-L","stage","-L","base","-L","live",t+"/t",t+"/b",t+"/o"],capture_output=True)
        return r.stdout
conf=[]
for q in L:
    s=over.get(q[0],q[1]);d=json.load(open(s+"/stage.json"))
    if q[0]!=target:
        pend={};dl=[];judge(s,d,pend,dl,q[0])
        for p,v in pend.items():cur[p]=v;own[p]=q[0]
        for p in dl:cur[p]=None;own[p]=q[0]
        continue
    shutil.copytree(s,newdir);nd=json.load(open(newdir+"/stage.json"))
    for p,h in d["bases"].items():
        tb=rd(s+"/tree/"+p);c=now(p)
        if tb is None or h is None or c is None or sha(c)==h or c==tb:continue
        bb=rd(s+"/base/"+h)
        if bb is None and (p,h) in tr:bb=rd(tr[(p,h)])
        if bb is None:print("NO-BASE",label(p));continue
        m=merge(tb,bb,c)
        if m is not None and (p,h) not in failed:print("ok",label(p));continue
        os.makedirs(newdir+"/base",exist_ok=True)
        ch=sha(c);open(newdir+"/base/"+ch,"wb").write(c);nd["bases"][p]=ch
        if m is not None:open(newdir+"/tree/"+p,"wb").write(m);print("REBASED",label(p),"after",own[p]);continue
        open(newdir+"/tree/"+p,"wb").write(markers(bb,tb,c));conf.append(p);print("CONFLICT",label(p),"after",own[p])
    json.dump(nd,open(newdir+"/stage.json","w"),ensure_ascii=False,indent=1)
    open(newdir+".conflicts","w").write("\n".join(conf));break

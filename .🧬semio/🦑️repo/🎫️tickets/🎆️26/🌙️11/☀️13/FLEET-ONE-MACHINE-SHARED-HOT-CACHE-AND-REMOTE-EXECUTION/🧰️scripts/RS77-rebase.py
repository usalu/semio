import sys,os,shutil,subprocess,tempfile,json
P="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
core=open(P+"/🧰️scripts/precheck/conflicts_core.py").read().split("n=int(sys.argv[2])")[0]
queue,oid,newdir,nid=sys.argv[1:5];forcelive=sys.argv[5:]
sys.argv=["x",queue,"300",P+"/🗑️generated/H403/train.log"]
__file__=P+"/🧰️scripts/precheck/conflicts_core.py"
exec(compile(core,__file__,"exec"))
q=[x for x in L if x[0]==oid][0];old=q[1];d=stages[old];anc=before(old)
assert not os.path.exists(newdir)
shutil.copytree(old,newdir,symlinks=False)
nd=json.load(open(newdir+"/stage.json"));nd["id"]=nid
conf=[]
def markers(base,theirs,ours):
    with tempfile.TemporaryDirectory() as t:
        for n,b in(("b",base),("t",theirs),("o",ours)):open(t+"/"+n,"wb").write(b)
        r=subprocess.run(["git","merge-file","-p","--diff3","-L","stage","-L","base","-L","live",t+"/t",t+"/b",t+"/o"],capture_output=True)
        return r.stdout
def oldbase(h):
    if h is None:return None
    b=rd(old+"/base/"+h)
    if b is not None:return b
    for o,op in trees.get(h,()):return rd(o+"/tree/"+op)
def cands_of(p):
    c=[o for o in anc if o!=old and os.path.exists(o+"/tree/"+p)]
    pf=[o for o in c if ids.get(o) in os.environ.get("PREFER","-").split(",")]
    if pf:return pf
    last=[o for o in c if not any(o in before(o2) for o2 in c if o2!=o)]
    return last
for p,h in d["bases"].items():
    lp=R+p;tp=newdir+"/tree/"+p
    lh=fsha(lp) if os.path.exists(lp) else None
    tb=rd(tp)
    cs=[] if any(x in p for x in forcelive) else cands_of(p)
    pred=[o for o,op in sorted(trees.get(h,())) if op==p and o in anc] if h else []
    if lh==h and not pred:continue
    if tb is None:print("notree",label(p));continue
    base=oldbase(h)
    if pred and not any(x in p for x in forcelive):
        if sim(old,p)[0] is not None:print("ok(chain)",label(p));continue
        fail=True
    elif pred:fail=True
    else:
        fail=lh is None or base is None or merge(tb,base,rd(lp)) is None or (bool(cs) and h is not None and (rd(old+"/base/"+h) is None or os.environ.get("FORCECHAIN")=="1"))
    if fail and cs:
        pref=os.environ.get("PREFER","").split(",")
        cs=sorted(cs,key=lambda o:(pref.index(ids.get(o)) if ids.get(o) in pref else 99,o not in [by.get(a) for a in aft[old]],ids.get(o,"")))
        pick=None
        for c in cs:
            r=sim(c,p)
            if r[0] is None:continue
            if pick is None:pick=(c,r)
            if ids.get(c) in pref and pref!=[""]:pick=(c,r);break
            if base is not None and merge(tb,base,r[0]) is not None:pick=(c,r);break
        print("  candidates",[ids.get(o) for o in cs],"pick",pick and ids.get(pick[0]))
        if pick is None:print("PRED-FAIL",label(p));continue
        c,r=pick
        ours=r[0];ctree=rd(c+"/tree/"+p);ch=sha(ctree)
        m=merge(tb,base,ours) if base is not None else None
        os.makedirs(newdir+"/base",exist_ok=True)
        open(newdir+"/base/"+ch,"wb").write(ctree);nd["bases"][p]=ch
        if m is None:
            open(tp,"wb").write(markers(base if base is not None else ctree,tb,ours));conf.append(p);print("CONFLICT(chain)",label(p),"on",ids.get(c))
        else:
            open(tp,"wb").write(m);print("merged(chain)",label(p),"on",ids.get(c))
        continue
    if lh is None:print("LIVE-GONE",label(p));continue
    if h is None:print("NEW-EXISTS",label(p));continue
    m=merge(tb,base,rd(lp))
    os.makedirs(newdir+"/base",exist_ok=True)
    shutil.copy(lp,newdir+"/base/"+lh);nd["bases"][p]=lh
    if m is None:
        open(tp,"wb").write(markers(base,tb,rd(lp)));conf.append(p);print("CONFLICT",label(p))
    else:
        open(tp,"wb").write(m);print("merged",label(p))
json.dump(nd,open(newdir+"/stage.json","w"),ensure_ascii=False,indent=1)
open(newdir+".conflicts","w").write("\n".join(conf))

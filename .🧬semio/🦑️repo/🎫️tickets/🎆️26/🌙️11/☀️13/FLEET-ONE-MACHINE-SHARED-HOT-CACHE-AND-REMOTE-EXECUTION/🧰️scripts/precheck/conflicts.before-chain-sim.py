import json,hashlib,os,subprocess,sys,re
R="/Users/ueli/Documents/semio/"
L=[l.split() for l in open(sys.argv[1]).read().splitlines() if l.strip()]
import glob
dirs={q[1] for q in L if len(q)>1}
for line in open(sys.argv[3]).read().splitlines() if len(sys.argv)>3 else []:
    if " START " in line: dirs.update(re.findall(r"(/Users/ueli/semio-wave-sp/\S+)",line))
trees={}
for s in dirs:
    try:dd=json.load(open(s+"/stage.json"))
    except Exception:continue
    for r,_,fs in os.walk(s+"/tree"):
        for fn in fs:
            f=os.path.join(r,fn);trees.setdefault(hashlib.sha256(open(f,"rb").read()).hexdigest(),set()).add((s,os.path.relpath(f,s+"/tree")))
running=dirs-{q[1] for q in L if len(q)>1}
by={q[0]:q[1] for q in L if len(q)>1};aft={q[1]:[x for x in (q[2].split(",") if len(q)>2 else []) if x] for q in L if len(q)>1}
def before(st):
    seen=set(running);todo=list(aft.get(st,[]))
    while todo:
        x=todo.pop()
        if x in by and by[x] not in seen:seen.add(by[x]);todo+=aft.get(by[x],[])
    return seen
n=int(sys.argv[2]) if len(sys.argv)>2 else 25
for q in L[:n]:
    if len(q)<2:continue
    try:d=json.load(open(q[1]+"/stage.json"))
    except Exception:print(q[0],"NO STAGE");continue
    bad=[];anc=before(q[1])
    for p,h in d["bases"].items():
        lp=R+p;tp=q[1]+"/tree/"+p
        lh=hashlib.sha256(open(lp,"rb").read()).hexdigest() if os.path.exists(lp) else None
        if lh==h:continue
        if any(o in anc and op==p for o,op in trees.get(h,())):continue
        if h is None and os.path.exists(tp) and hashlib.sha256(open(tp,'rb').read()).hexdigest()!=lh and lh is None:continue
        if h is None:
            if lh and os.path.exists(tp) and open(tp,"rb").read()!=open(lp,"rb").read():bad.append("new-exists:"+p.split("/")[-2])
            continue
        if lh is None:bad.append("live-gone:"+p.split("/")[-2]);continue
        bp=q[1]+"/base/"+h
        if not os.path.exists(bp):bad.append("no-base:"+p.split("/")[-2]);continue
        if not os.path.exists(tp):continue
        r=subprocess.run(["git","merge-file","-p",tp,bp,lp],capture_output=True)
        if r.returncode!=0:bad.append("conflict:"+p.split("/")[-2])
    print(q[0],"OK" if not bad else bad)

import json,hashlib,os,sys,subprocess,tempfile
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","precheck"))
import refined_merge,put
R=put.R
sha=lambda b:hashlib.sha256(b).hexdigest()
RN=os.path.join(os.path.dirname(os.path.abspath(__file__)),"renew.json")
renew=json.load(open(RN)) if os.path.exists(RN) else {}
def m3(ob,tb,nb):
    if b"\r" in ob and b"\r" not in tb: ob=ob.replace(b"\r\n",b"\n")
    o,m,_,_=refined_merge.merge_refined(ob,tb,nb)
    if m is not None and o in("clean","refined"):return o,(m if isinstance(m,bytes) else m.encode())
    with tempfile.TemporaryDirectory() as t:
        for n,b in(("t",tb),("o",ob),("n",nb)):open(t+"/"+n,"wb").write(b)
        r=subprocess.run(["git","merge-file","-p","-L","stage","-L","oldbase","-L","new",t+"/t",t+"/o",t+"/n"],capture_output=True)
        return ("clean" if r.returncode==0 else "conflict"),r.stdout
def restage(s,dry=False,only=None):
    s=s.rstrip("/");d=json.load(open(s+"/stage.json"));bad=[]
    olds={}
    for r,_,fs in os.walk(s+"/tree"):
        for fn in fs:
            f=os.path.join(r,fn);olds[os.path.relpath(f,s+"/tree")]=(sha(open(f,"rb").read()),f)
    for p,h in list(d["bases"].items()):
        if only and not any(o in p for o in only):continue
        tp=s+"/tree/"+p
        if h is None or not os.path.exists(tp):continue
        key=p+"@"+h
        if key in renew:nb=open(renew[key],"rb").read()
        elif os.path.exists(R+p):nb=open(R+p,"rb").read()
        else:print("live-gone",p[-70:]);bad.append(p);continue
        if sha(nb)==h:continue
        bp=s+"/base/"+h
        if not os.path.exists(bp):print("no-base",p[-70:]);bad.append(p);continue
        tb=open(tp,"rb").read();o,m=m3(open(bp,"rb").read(),tb,nb)
        print(o,"chain" if key in renew else "live",p[-70:])
        if o=="conflict":
            open(os.environ["SC"]+"/conf-"+os.path.basename(s)+"-"+sha(p.encode())[:6]+".txt","wb").write(m);bad.append(p);continue
        if dry:continue
        put.atomic(tp,m);put.atomic(s+"/base/"+sha(nb),nb);d["bases"][p]=sha(nb)
        put.atomic(s+"/stage.json",json.dumps(d,ensure_ascii=False,indent=1).encode())
    if not dry:
        for p,(oh,f) in olds.items():
            nh=sha(open(f,"rb").read())
            if nh!=oh or p+"@"+oh not in renew:
                ent=os.environ["SC"]+"/tree-"+nh[:12]+"-"+sha(p.encode())[:6];open(ent,"wb").write(open(f,"rb").read());renew[p+"@"+oh]=ent
    renew2={k:v for k,v in renew.items() if v};json.dump(renew2,open(RN,"w"))
    return bad
if __name__=="__main__":
    print("bad",restage(sys.argv[1],dry=os.environ.get("DRY")=="1",only=sys.argv[2:]))

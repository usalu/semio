import json,hashlib,os,subprocess,sys,tempfile
R="/Users/ueli/Documents/semio/"
sha=lambda b:hashlib.sha256(b).hexdigest()
s=sys.argv[1]
d=json.load(open(s+"/stage.json"))
for p,h in d["bases"].items():
    lp=R+p;tp=s+"/tree/"+p
    lb=open(lp,"rb").read() if os.path.exists(lp) else None
    lh=sha(lb) if lb is not None else None
    if lh==h:continue
    tb=open(tp,"rb").read() if os.path.exists(tp) else None
    st="?"
    if tb is not None and lb is not None and h and os.path.exists(s+"/base/"+h):
        t=tempfile.mkdtemp();fs=[]
        for i,b in enumerate((tb,open(s+"/base/"+h,"rb").read(),lb)):
            f=t+"/m%d"%i;open(f,"wb").write(b);fs.append(f)
        r=subprocess.run(["git","merge-file","-p"]+fs,capture_output=True);st="clean" if r.returncode==0 else "CONFLICT(%d)"%r.returncode
    elif tb is not None and lb is not None and tb==lb: st="live==stage"
    print(st,"base=%s"%(h and h[:8]),"live=%s"%(lh and lh[:8]),"tree=%s"%(tb is not None and sha(tb)[:8]),p)

import json,hashlib,sys,os,subprocess,shutil,tempfile
mode,d=sys.argv[1],sys.argv[2].rstrip("/")
overlay=sys.argv[3] if len(sys.argv)>3 else None
sha=lambda b:hashlib.sha256(b).hexdigest()
j=json.load(open(d+"/stage.json"))
merged=d+"/merged"
def build():
    out={}
    for root,_,files in os.walk(d+"/tree"):
        for f in files:
            t=os.path.join(root,f);p=os.path.relpath(t,d+"/tree")
            tb=open(t,"rb").read();base=j["bases"].get(p)
            if base is not None and sha(tb)==base: continue
            live=open(p,"rb").read() if os.path.exists(p) else None
            lh=sha(live) if live is not None else None
            if lh==base: out[p]=(tb,lh)
            else:
                bb=open(d+"/base/"+base,"rb").read() if base else b""
                with tempfile.TemporaryDirectory() as td:
                    for n,b in(("c",live or b""),("b",bb),("o",tb)): open(td+"/"+n,"wb").write(b)
                    r=subprocess.run(["git","merge-file","-p",td+"/c",td+"/b",td+"/o"],capture_output=True)
                if r.returncode!=0: print("CONFLICT",p,r.returncode);sys.exit(2)
                out[p]=(r.stdout,lh);print("rebased",p.split("/",6)[-1])
    return out
out=build()
if mode=="merge":
    shutil.rmtree(merged,ignore_errors=True)
    for p,(b,lh) in out.items():
        os.makedirs(os.path.dirname(merged+"/"+p),exist_ok=True);open(merged+"/"+p,"wb").write(b)
        if overlay:
            os.makedirs(os.path.dirname(overlay+"/"+p),exist_ok=True)
            if os.path.islink(overlay+"/"+p): os.unlink(overlay+"/"+p)
            open(overlay+"/"+p,"wb").write(b)
    json.dump({p:lh for p,(b,lh) in out.items()},open(d+"/merged.json","w"))
    print(len(out),"files merged")
elif mode=="apply":
    for p,(b,lh) in out.items():
        if sha(b)!=sha(open(d+"/merged/"+p,"rb").read()): print("MERGE DIFFERS",p);sys.exit(3)
    todo=[(p,b,lh) for p,(b,lh) in out.items() if (sha(open(p,"rb").read()) if os.path.exists(p) else None)!=sha(b)]
    tmps=[]
    try:
        for p,b,lh in todo:
            os.makedirs(os.path.dirname(p),exist_ok=True)
            t=p+".land.tmp";open(t,"wb").write(b);tmps.append((t,p))
        for p,b,lh in todo:
            cur=sha(open(p,"rb").read()) if os.path.exists(p) else None
            if cur!=lh: raise SystemExit("ABORT: changed just before write "+p)
    except BaseException as e:
        for t,_ in tmps:
            try: os.unlink(t)
            except OSError: pass
        print(e);sys.exit(4)
    for t,p in tmps: os.replace(t,p)
    print("landed",len(tmps),"files; already current",len(out)-len(tmps))

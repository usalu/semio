"""take-peer.py <origin> <live|base|both> <path>…: puts an origin's version of the files into the live tree and/or the base, with backup, and prints the change"""
import json,subprocess,os,base64,hashlib,sys,shutil,difflib,time
o,where,*ps=sys.argv[1:]; L="/Users/ueli/Documents/semio"; B="/Users/ueli/semio-draw-backup-2026-12-23/base-for-cut"; K="/Users/ueli/semio-draw-backup-2026-12-23/before-peer-dec24"
out=subprocess.run(["repo","fleet","mesh","call",o,"read","--input="+json.dumps({"paths":ps},ensure_ascii=False)],capture_output=True,text=True,env={**os.environ,"SEMIO_LANGUAGE":"en"},cwd=L).stdout
for r in json.loads(out)["result"]["rows"]:
    if "base64" not in r: print("ABSENT there",r["path"][-90:],r.get("error")); continue
    b=base64.b64decode(r["base64"]); assert hashlib.sha256(b).hexdigest()[:40]==r["sha256"][:40]
    for tag,root in (("live",L),("base",B)):
        if where not in (tag,"both"): continue
        q=os.path.join(root,r["path"]); old=open(q,"rb").read() if os.path.exists(q) else None
        if old==b: print(tag,"already there",r["path"][-80:]); continue
        if old is not None:
            k=os.path.join(K,tag,r["path"]); os.makedirs(os.path.dirname(k),exist_ok=True)
            if not os.path.exists(k): shutil.copy2(q,k)
            os.chmod(q,0o644)
        os.makedirs(os.path.dirname(q),exist_ok=True); open(q,"wb").write(b)
        d=[l for l in difflib.unified_diff((old or b"").decode().splitlines(),b.decode().splitlines(),n=0,lineterm="") if l[:1] in "+-" and l[:3] not in("+++","---")]
        print(tag,"new" if old is None else "changed","-",sum(l[0]=="-" for l in d),"+",sum(l[0]=="+" for l in d),r["path"][-85:]); 
        if old is not None: print("\n".join("     "+l[:180] for l in d if l[0]=="-")[:900])

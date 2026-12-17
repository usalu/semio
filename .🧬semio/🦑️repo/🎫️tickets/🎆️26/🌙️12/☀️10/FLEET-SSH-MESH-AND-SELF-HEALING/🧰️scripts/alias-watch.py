#!/usr/bin/env python3
"""Keeps a store snapshot named after the digest that each old native machine waits for (`pending.code` of its attestation), holding the current native binary. The fleet duties of the native daemon (`offered`) admit a digest with a snapshot at once and `native::fetch` stages its binary. Stops watching an origin once it no longer attests the old binary."""
import glob,json,os,sys,time
store,source,old,minutes=sys.argv[1],sys.argv[2],sys.argv[3],float(sys.argv[4])
origins=sys.argv[5:]
base=os.path.join(store,"v1","bootstrap","code")
src=glob.glob(os.path.join(base,source+"*"))[0]
seal=json.load(open(os.path.join(src,"sealed.json")))
done=set(); moved=set(); end=time.time()+minutes*60
def log(*a): print(time.strftime("%H:%M:%S"),*a,flush=True)
def alias(digest):
    target=os.path.join(base,digest)
    if os.path.exists(os.path.join(target,"sealed.json")): return False
    temporary=os.path.join(base,f".tmp-heal-g1-server-{os.getpid()}-{digest[:8]}")
    for row in seal["files"]:
        to=os.path.join(temporary,"files",*row["path"].split("/")); os.makedirs(os.path.dirname(to),exist_ok=True)
        os.link(os.path.join(src,"files",*row["path"].split("/")),to)
    sealed=dict(seal,digest=digest,createdMs=seal["createdMs"]-1000)
    open(os.path.join(temporary,"sealed.json"),"w").write(json.dumps(sealed,ensure_ascii=False,separators=(",",":")))
    os.rename(temporary,target); return True
while time.time()<end and len(moved)<len(origins):
    for origin in origins:
        if origin in moved: continue
        try: d=json.load(open(os.path.join(store,"v1","origins",origin,"attest.json")))
        except Exception: continue
        if not d.get("code","").startswith(old):
            moved.add(origin); log(origin,"moved to",d.get("code","")[:12]); continue
        p=(d.get("pending") or {}).get("code")
        if p and p not in done:
            done.add(p)
            try: log(origin,"pending",p[:12],"published" if alias(p) else "exists")
            except Exception as e: log(origin,"alias failed",e)
    time.sleep(2)
log("end; moved",sorted(moved))

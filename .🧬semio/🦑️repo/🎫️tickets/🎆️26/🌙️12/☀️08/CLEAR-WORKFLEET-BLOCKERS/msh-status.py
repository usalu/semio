import subprocess,json,sys,os
M=os.path.expanduser("~/Library/Application Support/semio/fleet/mesh/mesh.mjs")
verb=sys.argv[1] if len(sys.argv)>1 else "status"
out=sys.argv[2] if len(sys.argv)>2 else None
ms=sys.argv[3:] or [f"g1-m{i:02d}" for i in range(1,20)]
for m in ms:
    try:
        p=subprocess.run(["node",M,"call",m,verb],capture_output=True,text=True,timeout=120)
        txt=p.stdout.strip() or p.stderr.strip()
    except Exception as e: txt=str(e)
    if out: open(f"{out}/{m}-{verb}.json","w").write(txt)
    try:
        j=json.loads(txt); r=j.get("result") or {}
        d=r.get("disk") or {}; b=(r.get("boot") or {})
        print(m,"ok" if j.get("ok") else "FAIL",r.get("bootVersion"),"free=%.1f"%(r.get("diskFreeBytes",0)/2**30),"blocked=",r.get("blocked"),"native=",((b.get("native") or {}).get("sourceDigest") or "")[:8],"phase=",(b.get("state") or {}).get("phase"),"stall=",(b.get("state") or {}).get("stall") or b.get("stall"),"swap=",(r.get("memory") or r.get("swap")))
    except Exception: print(m,"NOJSON",txt[:160].replace("\n"," "))

"""The clean-up results of every worker after a landing: each new published result with its classes, bytes, refusal and free disk space. Usage: collect-after.py <HH:MM:SS>. Runs six hours, prints one line per new result. Reads only."""
import json,os,sys,time
O="/Users/Shared/semio-store/v1/origins/";L=time.mktime(time.strptime(time.strftime("%Y-%m-%d ")+sys.argv[1],"%Y-%m-%d %H:%M:%S"))*1000;seen={};end=time.time()+6*3600
def rec(m,f):
    try: return json.load(open(O+m+"/"+f,encoding="utf-8"))
    except Exception: return {}
while time.time()<end:
    for m in sorted(x for x in os.listdir(O) if x.startswith("g1-m")):
        for f in ["collect-last.json"]+[x for x in os.listdir(O+m) if x.startswith("collect-result-")]:
            try:
                if os.path.getmtime(O+m+"/"+f)*1000<L: continue
            except OSError: continue
            r=rec(m,f);r=r.get("result") or r
            if not r.get("startedAtMs") or r["startedAtMs"]<L or r.get("state") in("running","queued") or r["id"] in seen: continue
            seen[r["id"]]=1;v=(rec(m,"serving.json").get("verdict") or {}).get("reason");I=[x["path"][:260] for c in r["classes"] for x in c.get("keptItems") or [] if str(x.get("path")).startswith("Image ")]
            print("COLLECT",m,time.strftime("%H:%M",time.localtime(r["startedAtMs"]/1000)),"DRY" if r.get("dryRun") else r["state"],"freed",round((r.get("bytes") or 0)/1e6),"MB, free",round(((rec(m,"host.json").get("disk") or {}).get("freeBytes") or 0)/2**30,1),"GiB, tools",v,"|",[(c["class"],c["state"],round(c["bytes"]/1e6),((c.get("refusal") or {}).get("en") or "")[-160:]) for c in r["classes"]],"|",I,flush=True)
    time.sleep(30)

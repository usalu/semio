"""🧹️ Asks the fleet's own collector on each named Mac, at most three at once, and prints per class what it frees and keeps, with the free disk before and after. Only the four classes of rebuildable build data; the collector decides itself what goes. Deletes nothing without `--real`. Usage: collect-round.py [--real] [--classes=<a,b>] <g1-m17>…"""
import concurrent.futures,glob,json,os,subprocess,sys,time
A=sys.argv[1:];real="--real" in A;C=next((x[10:] for x in A if x.startswith("--classes=")),"overlays,leaked-images,build-outputs,repository-partitions");M=[x for x in A if x.startswith("g1-")];O="/Users/Shared/semio-store/v1/origins/";G=2**30
def free(m):
  try:h=json.load(open(O+m+"/host.json"));return round(h["disk"]["freeBytes"]/G,1),time.strftime("%H:%M:%S",time.localtime(h["atMs"]/1000))
  except(OSError,ValueError,KeyError):return None,"?"
def one(m):
  b=free(m);t=time.time();cmd=["repo","--language=en","fleet","collect",m,"--what="+C,"--wait=420"]+([] if real else ["--dry-run"])
  try:r=subprocess.run(cmd,capture_output=True,text=True,timeout=500)
  except subprocess.TimeoutExpired:return m,b,None,"no answer in 500 s"
  F=[f for f in glob.glob(O+m+"/collect-result-*.json") if os.path.getmtime(f)>t-5];D=[]
  for f in F:
    try:d=json.load(open(f));d=d.get("result",d)
    except(OSError,ValueError):continue
    if d.get("requester")=="g1-server" and d.get("startedAtMs",0)/1000>t-10 and bool(d.get("dryRun"))==(not real):D.append(d)
  if not D:return m,b,None,(r.stdout+r.stderr).strip().split("\n")[-1][:200]
  return m,b,max(D,key=lambda d:d["startedAtMs"]),""
print("real run" if real else "dry run",time.strftime("%H:%M:%S"),C,flush=True)
with concurrent.futures.ThreadPoolExecutor(3) as pool:
  for m,b,d,e in (f.result() for f in concurrent.futures.as_completed([pool.submit(one,m) for m in M])):
    print(f"\n== {m} free before {b[0]} ({b[1]})",e,flush=True)
    if d is None:continue
    print("  ",d["state"],"total",round(d.get("bytes",0)/G,2),"GiB, id",d["id"])
    for c in d["classes"]:
      print("   -",c["class"],c["state"],round(c.get("bytes",0)/G,2),"kept",[(k["reason"],k["count"],round(k["bytes"]/G,2)) for k in c.get("kept") or []],str((c.get("refusal") or {}).get("en",""))[:260])
      for i in sorted(c.get("items") or [],key=lambda i:-i["bytes"])[:8]:print("       goes ",round(i["bytes"]/G,2),i["path"][-110:],i["reason"])
      for i in sorted(c.get("keptItems") or [],key=lambda i:-i["bytes"])[:4]:
        if i["bytes"]>5e7:print("       stays",round(i["bytes"]/G,2),i["path"][-110:],i["reason"])

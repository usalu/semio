import hashlib,json,os,statistics,subprocess,sys,time
from pathlib import Path
T=Path(__file__).parent;G=T/"🗑️generated";root=Path.cwd();subjects={k:G/"cs"/name/"repo" for k,name in [("before","batch-graph-22aa75cf8c78"),("after","current-stale-assembly-818324833cf6")]}
prefix="apfs-public"
if len(sys.argv)==4:
 subjects={"before":Path(sys.argv[1]),"after":Path(sys.argv[2])}
 prefix=sys.argv[3]
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();before={k:sha(p) for k,p in subjects.items()};rows=[];pairs=[]
def stable(x):
 if isinstance(x,list):return [stable(y) for y in x]
 if isinstance(x,dict):return {k:stable(v) for k,v in x.items() if k not in {"generatedAtMs","pressureBytes","usedBytes","demandBytes","quotaBytes","excessBytes","evictBytes","blockedBytes","contentLimitBytes","hostAllocatedBytes","reclaimableBytes","freeBytes","availableBytes","resizeToBytes","recordedAtMs"}}
 return x
for i in range(7):
 pair={}
 for k in (["before","after"] if i%2==0 else ["after","before"]):
  t=time.monotonic_ns();p=subprocess.run([subjects[k],"--lang=en","cache","status","--area=rust","--json"],cwd=root,capture_output=True,timeout=20);ms=(time.monotonic_ns()-t)/1e6;assert p.returncode==0,(k,p.stderr);d=json.loads(p.stdout);row=d["partitions"][0];assert row["id"]=="rust" and row["state"]=="mounted" and 0<row["usedBytes"]<=row["capacityBytes"];pair[k]=d;rows.append({"i":i,"subject":k,"ms":ms,"rustUsed":row["usedBytes"]})
 if stable(pair["before"])!=stable(pair["after"]):(G/"routes"/f"{prefix}-diff-{i}.json").write_text(json.dumps({k:stable(v) for k,v in pair.items()},indent=2))
 pairs.append({"iteration":i,"staticEqual":stable(pair["before"])==stable(pair["after"]),"usedDifference":pair["after"]["partitions"][0]["usedBytes"]-pair["before"]["partitions"][0]["usedBytes"]})
assert before=={k:sha(v) for k,v in subjects.items()};report={"subjects":before,"rows":rows,"pairs":pairs,"medianMs":{k:statistics.median(r["ms"] for r in rows if r["subject"]==k) for k in subjects}};(G/"routes"/(prefix+"-cache-comparison.json")).write_text(json.dumps(report,indent=2));print(json.dumps(report))

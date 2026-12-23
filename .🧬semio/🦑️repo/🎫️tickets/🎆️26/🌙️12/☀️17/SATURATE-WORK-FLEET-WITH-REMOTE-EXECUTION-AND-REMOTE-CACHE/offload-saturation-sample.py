import json, os, subprocess, sys, time, glob
out, interval, count = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
root="/Users/ueli/Documents/semio"
def ask(*args):
    r = subprocess.run(["repo","fleet","status","--json","--language=en",*args],capture_output=True,text=True,timeout=110,cwd=root)
    return json.loads(r.stdout)
for i in range(count):
    t0=time.time()
    row={"at":time.strftime("%Y-%m-%dT%H:%M:%S")}
    try:
        h=ask("--section=hosts")
        ws=[w for w in h["workers"] if w.get("execution") and w["state"]!="offline"]
        row["execution"]=h["totals"]["execution"]
        row["cores"]=h["totals"]["cores"]
        row["workers"]={w["origin"]:{"s":w["execution"]["state"],"r":w["execution"]["running"],"q":w["execution"]["queued"],"h":w["execution"]["headroom"],"p":w["memory"]["pressure"],"a":w["memory"]["availableMegabytes"]} for w in ws}
        row["danger"]=[w["origin"] for w in h["workers"] if w["state"]!="offline" and w["memory"]["pressure"]=="danger"]
        row["pressureWarn"]=[w["origin"] for w in h["workers"] if w["state"]!="offline" and w["memory"]["pressure"] not in ("normal",None)]
        row["counters"]={os.path.basename(p):os.path.getsize(p) for d in ("reason","out","fellBack","refused") for p in [*glob.glob(root+"/.cache/f/offload-counters/"+d+"/*"),root+"/.cache/f/offload-counters/"+d] if os.path.isfile(p)}
    except Exception as e:
        row["error"]=repr(e)[:300]
    with open(out,"a") as f: f.write(json.dumps(row,ensure_ascii=False)+"\n")
    time.sleep(max(0,interval-(time.time()-t0)))

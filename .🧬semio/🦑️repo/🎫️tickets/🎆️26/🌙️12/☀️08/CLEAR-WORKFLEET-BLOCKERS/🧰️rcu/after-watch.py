import json,subprocess,sys,time,datetime,os
T=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RESULT=os.path.join(T,"result-rcu.md")
ROOT="/Users/ueli/Documents/semio"
BEFORE={"exec.decline.local-slot":[0,717,3215],"exec.offload.out":[0,196,407],"exec.decline.cheap":[2,97,1443],"exec.decline.no-idle-machine":[0,7,15]}
NEW=["exec.decline.local-slot.fleet-idle","exec.decline.local-slot.fleet-busy"]
ROWS=["exec.decline.local-slot"]+NEW+["exec.offload.out","exec.decline.cheap","exec.decline.no-idle-machine","exec.offload.fellback","build.units.compiled"]
MINIMUM_SECONDS=3600
POLL=300
GIVE_UP=12*3600
def rates():
    out=subprocess.run(["repo","fleet","status","--json","--section=rates","--language=en"],cwd=ROOT,capture_output=True,text=True,timeout=120).stdout
    return json.loads(out)["sections"]["rates"]["fleet"]
start=time.time()
while True:
    time.sleep(POLL)
    try:r=rates()
    except Exception:continue
    seen=sum(r.get(i,[0,0,0])[1] for i in NEW)
    waited=time.time()-start
    if (waited>=MINIMUM_SECONDS and seen>0) or waited>=GIVE_UP:break
stamp=datetime.datetime.now().strftime("%Y-%m-%d %H:%M")
lines=["","### Round 10/11 after table (read by T/🧰️rcu/after-watch.py at %s, %d min after arming; windows 5 min / 1 h / 24 h, all origins)"%(stamp,int(waited/60)),"","| counter | before | after |","|---|---|---|"]
for i in ROWS:
    lines.append("| %s | %s | %s |"%(i,"/".join(map(str,BEFORE[i])) if i in BEFORE else "n/a (new)","/".join(map(str,r.get(i,[0,0,0])))))
if seen==0:lines+=["","The new local-slot fleet-state counters stayed at 0 for the whole watch: the promoted script has not run in a build yet (or no build ran); read again later."]
open(RESULT,"a",encoding="utf8").write("\n".join(lines)+"\n")
print("written")

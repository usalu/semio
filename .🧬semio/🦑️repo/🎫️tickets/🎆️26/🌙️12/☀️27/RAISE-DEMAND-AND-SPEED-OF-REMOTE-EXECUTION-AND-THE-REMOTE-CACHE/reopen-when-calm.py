"""⏳️ Waits until a worker that its own watcher closed has been calm for 30 minutes without a gap (every sync round below <seconds>, no memory danger, disk at least 3 GiB above the closing limit, fresh records), then starts open-for-units.py for it. Ends without opening when somebody else's mark stands there; a mark of remote-cache-exec counts as ours when its reason ends with "then after 30 calm minutes" (start it then only when the word named there has been given). A single job let past the mark meanwhile starts the 30 minutes anew. Usage, from the checkout root on the hub: python3 -I reopen-when-calm.py <worker> <round seconds> <disk GiB limit> <log>"""
import json,os,subprocess,sys,time
W,longest,floor,log=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]),sys.argv[4];HERE=os.path.dirname(os.path.abspath(__file__))+"/";B=f"/Users/Shared/semio-store/v1/origins/{W}/";MARKS=".cache/f/sidecars/build-scheduler.drain.json"
def say(*w):open(log,"a").write(time.strftime("%Y-%m-%dT%H:%M:%S ")+" ".join(map(str,w))+"\n")
since=time.time();told=0;last=None;say("waiting for 30 calm minutes, rounds below",longest,"s")
while time.time()-since<1800:
    time.sleep(10)
    row=next((r for r in json.load(open(MARKS))["rows"] if r["origin"]==W and r["untilMs"]>time.time()*1000),None)
    if row is None and subprocess.run(["pgrep","-f","one-job-past-a-mark.py "+W],capture_output=True).returncode==0:since=time.time();continue
    if row is None or not (row["reason"].startswith("closed by its watcher") or row["setBy"]=="remote-cache-exec" and row["reason"].endswith("then after 30 calm minutes")):say("not ours to open:",row and row["reason"]);sys.exit(3)
    try:a=json.load(open(B+"activity.json"));m=json.load(open(B+"memory.json"))
    except (OSError,ValueError):continue
    disk=m["host"]["swapVolumeFreeMegabytes"]/1024;old=time.time()-min(a["wallMs"],m["atMs"])/1000
    why=f"round {a['turnMs']/1000:.0f} s" if a["turnMs"]/1000>=longest else "danger" if m["level"]=="danger" else f"disk {disk:.1f}" if disk<floor+3 else f"records {old:.0f} s old" if old>300 else None
    if why:
        if why!=last and time.time()-told>60:told=time.time();say("not calm:",why)
        since=time.time()
    last=why
say("30 calm minutes, opening");os.execv(sys.executable,[sys.executable,"-I",HERE+"open-for-units.py",W,"24",str(int(floor)),"240",log])

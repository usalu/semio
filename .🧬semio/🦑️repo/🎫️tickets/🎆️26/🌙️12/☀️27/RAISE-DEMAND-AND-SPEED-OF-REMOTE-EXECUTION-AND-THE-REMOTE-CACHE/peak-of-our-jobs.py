"""📏️ Follows the jobs of this hub on one machine by the published records alone and writes, for each job that has ended, its longest observed memory, the lowest available memory and free disk of the machine and every level but calm. The booking record names no job: so the longest observed memory is also kept for the readings in which the job was alone there (`alone`, with their number); only that figure belongs to it for certain. Readings every 5 s, records are up to a minute old, so short peaks are missed. Usage, from the checkout root on the hub: python3 -I peak-of-our-jobs.py <machine> <hours> <log>"""
import json,sys,time
W,hours,log=sys.argv[1],float(sys.argv[2]),sys.argv[3];B=f"/Users/Shared/semio-store/v1/origins/{W}/";OPS=".cache/f/sidecars/build-scheduler.operations.json";load=lambda p:json.load(open(p));run={};end=time.time()+hours*3600
def say(*w):open(log,"a").write(time.strftime("%Y-%m-%dT%H:%M:%S ")+" ".join(map(str,w))+"\n")
say("follows",W)
while time.time()<end:
    time.sleep(5)
    try:ops=[r for r in load(OPS)["operations"] if (r.get("worker")or{}).get("origin")==W];g=load(B+"grants.json");m=load(B+"memory.json");h=load(B+"host.json")
    except (OSError,ValueError):continue
    seen=max([x["observedMegabytes"] or 0 for x in g["top"] if x["operation"]=="remote-execution"],default=0);now={r["id"] for r in ops if r.get("requester")=="g1-server"}
    for i in now:
        if i not in run:run[i]={"alone":0,"n":0,"when":None,"peak":0,"low":10**9,"disk":10**9,"levels":set(),"with":0,"at":time.time()};say("job",i,"seen, booked",next(r.get("peakMegabytes") for r in ops if r["id"]==i),"MB")
        x=run[i];x["when"]=time.strftime("%H:%M:%S") if seen>x["peak"] else x["when"];x["peak"]=max(x["peak"],seen);old=time.time()-g["atMs"]/1000>60 if "atMs" in g else False
        if len(ops)==1 and time.time()-x["at"]>60 and not old:x["alone"]=max(x["alone"],seen);x["n"]+=1
        x["low"]=min(x["low"],m["host"]["availableMegabytes"]);x["disk"]=min(x["disk"],h["disk"]["freeBytes"]/2**30);x["with"]=max(x["with"],len(ops)-1)
        if m["level"]!="calm":x["levels"].add(m["level"])
    for i in [i for i in run if i not in now]:
        x=run.pop(i);say("job",i,"ended after",round(time.time()-x["at"]),"s | alone at most",x["alone"],f"MB in {x['n']} readings | with others at most",x["peak"],"MB at",x["when"],"| machine: lowest available",x["low"],"MB, lowest disk",round(x["disk"],1),"GiB, levels",sorted(x["levels"]) or "calm","| other jobs beside it at most",x["with"])
say("the agreed end")

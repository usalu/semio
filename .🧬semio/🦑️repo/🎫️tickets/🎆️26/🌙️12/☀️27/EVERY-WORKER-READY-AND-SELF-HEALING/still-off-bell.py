"""🔕 Watches, from the store only, that the Macs whose sync was switched off stay off: the switch is one file, and a missing file counts as on. Every 5 seconds it reads the step each service publishes. RING when a Mac whose record is fresh shows a step that only a running sync has (`publish`, `follow`, `git`, `walk`, `hot`, `watch`) in two looks, when it has not shown `sync-paused` for fifteen minutes although it reports, or when its journal grows. Switches nothing. Usage: still-off-bell.py <hours> <log> <g1-m02> …"""
import glob,json,os,sys,time
S="/Users/Shared/semio-store/v1/origins/";end=time.time()+float(sys.argv[1])*3600;M=sys.argv[3:];seen={m:time.time() for m in M};odd={m:0 for m in M};first=set();size=lambda m:sum(os.path.getsize(f) for f in glob.glob(S+m+"/segments/*.jsonl") if "/._" not in f);was={m:size(m) for m in M};last={}
def say(*x):
    with open(sys.argv[2],"a") as h:print(time.strftime("%d. %T"),*x,file=h)
    print(time.strftime("%d. %T"),*x,flush=True)
say("watching",*M);told=False
while time.time()<end:
    for m in M:
        try:a=json.load(open(S+m+"/activity.json"))
        except (OSError,ValueError):continue
        if size(m)>was[m]:say("RING",m,"its journal grew by",size(m)-was[m],"bytes");sys.exit(0)
        if a["wallMs"]==last.get(m) or time.time()-a["wallMs"]/1000>120:
            if time.time()-a["wallMs"]/1000>120:seen[m]=time.time()
            continue
        last[m]=a["wallMs"];s=a.get("stage")
        if s=="sync-paused":seen[m]=time.time();odd[m]=0;first.add(m)
        elif s in("publish","follow","git","walk","hot","watch"):
            odd[m]+=1
            if odd[m]>=2:say("RING",m,"shows the step",s,"twice: its sync may be on");sys.exit(0)
        if time.time()-seen[m]>900:say("RING",m,"has not shown sync-paused for fifteen minutes, last step",s);sys.exit(0)
    if not told and len(first)==len(M):say("all seen off");told=True
    time.sleep(5)

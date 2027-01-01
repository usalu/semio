"""🕳️ Runs prepared small jobs one after the other, each on the first machine where nobody has waited for five minutes and where memory and disk lie above the floors; a job that gave way is sent again into the next gap. A red compile ends the row at once. Tests go only where the fence is; a machine whose mark leaves the decision to a person is never taken. The line of a job is read anew before each try, so its folder can be changed while it waits. Before and after each job the machine's own sync must be the same. Jobs: rce-logs/20261231/gap-jobs.jsonl, a line {"id","machines","test","memory","seconds","words"}. Usage, from the checkout root on the hub: python3 -I gap-runner.py <HHMM to stop> <job id>…"""
import json,os,re,subprocess,sys,time
S=os.path.expanduser("~/.local/share/semio/");H=S+"rce-watch/";R=S+"rce-logs/20261231/";B="/Users/Shared/semio-store/v1/origins/";FLOOR={"g1-m17":16,"g1-m22":16};J={x["id"]:x for x in map(json.loads,open(R+"gap-jobs.jsonl"))};free={}
say=lambda *a:print(time.strftime("%T"),*a,flush=True,file=sys.stderr)
def look(m,need):
    try:
        h=json.load(open(B+m+"/memory.json"));w=json.load(open(B+m+"/waiters.json"));a=json.load(open(B+m+"/sidecar-code.json"))["roles"]["agent"]["current"];d=[x for x in json.load(open(".cache/f/sidecars/build-scheduler.drain.json"))["rows"] if x["origin"]==m and x["untilMs"]>time.time()*1000]
        ok=not any(re.search(r"user|person|ueli|decides",x["reason"]) for x in d) and time.time()-min(h["atMs"],w["atMs"])/1000<180 and h["level"]=="calm" and not h["hold"] and w["count"]==0 and a and h["host"]["swapVolumeFreeMegabytes"]/1024>=FLOOR.get(m,10)+1
        if not ok:free.pop(m,None)
        else:free.setdefault(m,time.time())
        return ok and w["grantableMegabytes"]>=need and time.time()-free[m]>=300
    except (OSError,KeyError,ValueError):free.pop(m,None);return False
begun={}
def sync(m):
    """The sync of a machine that holds unsent work and is kept still must be wholly the noted one; of every other machine, where people send, only its start must be the same."""
    if m in("g1-m17","g1-m22"):
        r=subprocess.run([sys.executable,"-I",H+"sync-of.py",m,"same"],capture_output=True,text=True);return r.returncode==0 and " SAME " in r.stdout
    s=json.load(open(B+m+"/activity.json"))["startedMs"];return begun.setdefault(m,s)==s
def result(m,i):
    p=R+f"queue-{m}.results.jsonl"
    return next((json.loads(l) for l in open(p) if l.strip() and json.loads(l)["id"]==i),None) if os.path.exists(p) else None
for i in sys.argv[2:]:
    j=J[i];n=0;told=0
    while time.strftime("%H%M")<sys.argv[1]:
        j=next(x for x in map(json.loads,open(R+"gap-jobs.jsonl")) if x["id"]==i)
        m=next((m for m in j["machines"] if look(m,j["memory"])),None);[look(x,0) for x in j["machines"]]
        if m is None:
            if time.time()-told>600:told=time.time();say(i,"waits for a gap; calm now:",{x[3:]:round((time.time()-t)/60) for x,t in free.items()})
            time.sleep(15);continue
        if not sync(m):say("its sync is not the noted one:",m,"left out");free.pop(m,None);time.sleep(60);continue
        if j.get("test") and subprocess.run([sys.executable,"-I",H+"fenced-there.py",m],capture_output=True).returncode:free.pop(m);continue
        n+=1;k=f"{i}@{m[3:]}.{n}";w=[x.replace("@OUT",S+k+"-out") for x in j["words"]];f=FLOOR.get(m,10)
        open(R+f"queue-{m}.jsonl","a").write(json.dumps({"id":k,"pool":True,"gap":True,"memory":j["memory"],"first":f+1,"last":f,"seconds":j["seconds"],"words":w},ensure_ascii=False)+"\n")
        if subprocess.run(["pgrep","-f",f"rce-watch/job-queue.py {m} "],capture_output=True).returncode:subprocess.run([sys.executable,"-I",H+"start-apart.py",R+f"queue-{m}.err","sh",H+"queue-start.sh",m],capture_output=True)
        say(k,"sent");r=None
        while r is None:time.sleep(3);r=result(m,k)
        if not sync(m):say("ATTENTION: the sync of",m,"changed during",k);sys.exit(2)
        say(k,"exit",r["exit"],r.get("seconds"),"s",str(r.get("limited") or r.get("stalled") or r.get("why") or "")[-200:]);p=S+k+"-out/cargo.log";t=open(p,errors="replace").read() if os.path.exists(p) else ""
        for l in re.findall(r"^running \d+ tests?$|^test result: .*$|^error(?:\[E\d+\])?: .*$",t,re.M)[:60]:say("  ",l[:220])
        for b in sorted(set(re.findall(r"^test (\S+) \.\.\. FAILED",t,re.M))):say("   RED",b)
        if r.get("limited") or r.get("stalled") or r["exit"] is None or not r.get("from"):free.pop(m,None);time.sleep(20);continue
        if r["exit"] and re.search(r"^error: could not compile",t,re.M):say("RED COMPILE, the row ends");sys.exit(1)
        break
    else:say("time is over before",i);sys.exit(3)
say("the row is done")

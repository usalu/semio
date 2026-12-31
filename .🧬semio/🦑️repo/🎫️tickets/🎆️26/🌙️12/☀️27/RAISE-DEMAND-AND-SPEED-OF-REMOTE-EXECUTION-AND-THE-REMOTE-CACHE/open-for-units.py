"""🚪️ Opens one drained worker for compile units and watches it, on the hub, without any session: takes the machine's mark back and sets it again (same reason, with the cause added) when a limit is broken, at the agreed end, or when this program ends in any way; a guard of its own session sets it when this process is killed outright. The class marks are not touched; the short mark of a trial window (class-trial.py takes it back itself) is waited out. A test or type check sent through `repo fleet run` closes it until that job has ended, then it opens again by itself while all limits hold; every other operation is counted and named (word of the main session, 30 December, 19:10). Closes for good at: disk below <GiB>, danger of the memory guard for 60 s, a sync round above <seconds>, a new sync process, or records older than five minutes. Logs every sync round. Usage, from the checkout root on the hub: python3 -I open-for-units.py <worker> <hours> <disk GiB> <round seconds> <log>"""
import json,os,signal,subprocess,sys,time
W,hours,floor,longest,log=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]),float(sys.argv[4]),sys.argv[5];BEAT=sys.argv[6] if len(sys.argv)>6 else None
os.environ.update(SEMIO_REPO_SELF_REINSTALL="off",BUN_RUNTIME_TRANSPILER_CACHE_PATH="0")
ENTRY="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🏃️entry/🟦️.ts";BUN=os.path.expanduser("~/.local/bin/bun");MARKS=".cache/f/sidecars/build-scheduler.drain.json";OPS=".cache/f/sidecars/build-scheduler.operations.json";B=f"/Users/Shared/semio-store/v1/origins/{W}/"
def say(*w):
    line=time.strftime("%Y-%m-%dT%H:%M:%S ")+" ".join(map(str,w));print(line,flush=True);open(log,"a").write(line+"\n")
mark=lambda:next((r for r in json.load(open(MARKS))["rows"] if r["origin"]==W and r["untilMs"]>time.time()*1000),None)
closing=lambda why:[BUN,ENTRY,"drain","set",W,"--reason="+f"closed by its watcher: {why}; opened only on the word of the main session".replace('"',"'")[:200],"--for=72h","--by=remote-cache-exec","--language=en"]
def run(words):
    r=subprocess.run(words,capture_output=True,text=True,timeout=60);say(r.returncode,(r.stdout+r.stderr).strip().split("\n")[-1][:220]);return r.returncode==0
GUARD="""import json,os,subprocess,sys,time
pid,marks,origin,words=int(sys.argv[1]),sys.argv[2],sys.argv[3],json.loads(sys.argv[4])
while True:
    try:os.kill(pid,0)
    except OSError:break
    time.sleep(1)
for _ in range(20):
    if any(r["origin"]==origin and r["untilMs"]>time.time()*1000 for r in json.load(open(marks))["rows"]):break
    subprocess.run(words,timeout=60,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL);time.sleep(6)
"""
def leave(n,_):raise SystemExit(f"signal {n}")
for n in(signal.SIGTERM,signal.SIGINT,signal.SIGHUP):signal.signal(n,leave)
OPENS="a test or type check runs here; opens again by itself when it has ended"
gates=lambda ops:[o for o in ops if (o.get("worker")or{}).get("origin")==W and any(x["name"]=="semio-operation" and x["value"] in("test","typecheck") or x["name"]=="semio-need-class" for x in o["platform"])]
def look():
    a=json.load(open(B+"activity.json"));m=json.load(open(B+"memory.json"));return a,m
first=mark();a,m=look();why="its watcher ended";start=a["startedMs"];disk=m["host"]["swapVolumeFreeMegabytes"]/1024
if first is None or disk<floor+3:raise SystemExit(f"not opened: marked {first is not None}, disk {disk:.1f}")
say("before:",W,"disk",round(disk,1),"round s",round(a["turnMs"]/1000),"mark was:",first["reason"])
subprocess.Popen([sys.executable,"-I","-c",GUARD,str(os.getpid()),MARKS,W,json.dumps(closing("its watcher was killed"))],start_new_session=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
seen=set();rounds=[];danger=None;end=time.time()+hours*3600;last=None;units=0;others={};quiet=None;bad=0;told=time.time()
try:
    if not run([BUN,ENTRY,"drain","clear",W,"--language=en"]):raise SystemExit("not opened")
    while time.time()<end:
        time.sleep(2)
        held=mark()
        if held is not None and held["reason"].startswith("trial window"):continue
        if held is not None and held["reason"].startswith(OPENS):
            try:busy=gates(json.load(open(OPS))["operations"])
            except (OSError,ValueError):continue
            if busy:quiet=None;continue
            quiet=quiet or time.time()
            if time.time()-quiet<15:continue
            a,m=look()
            if m["host"]["swapVolumeFreeMegabytes"]/1024<floor or m["level"]=="danger" or a["turnMs"]/1000>longest or a["startedMs"]!=start:continue
            run([BUN,ENTRY,"drain","clear",W,"--language=en"]);quiet=None;continue
        if held is not None:why=None;say("marked by somebody else, the watch ends:",held["reason"]);break
        try:ops=json.load(open(OPS))["operations"]
        except (OSError,ValueError):ops=[]
        for r in ops:
            k=(r["id"],r.get("attempt"))
            if (r.get("worker")or{}).get("origin")!=W or k in seen:continue
            seen.add(k);p={x["name"]:x["value"] for x in r["platform"]};say("job",r["id"][:8],"from",r.get("requester"),"MB",r.get("peakMegabytes"),p.get("semio-operation",""),p.get("semio-need-class",""))
            kind=p.get("semio-operation")or p.get("semio-need-class")
            if kind is None:units+=1;continue
            others[kind]=others.get(kind,0)+1;say("OTHER JOB",kind,"from",r.get("requester"),"counted:",others)
            if kind in("test","typecheck","test-file"):run([BUN,ENTRY,"drain","set",W,"--reason="+OPENS,"--for=6h","--by=remote-cache-exec","--language=en"]);quiet=None
        try:a,m=look();bad=0
        except (OSError,ValueError):
            bad+=1
            if bad>=150:why="its records are unreadable";raise SystemExit(why)
            continue
        disk=m["host"]["swapVolumeFreeMegabytes"]/1024;danger=(danger or time.time()) if m["level"]=="danger" else None
        if a["turnMs"]!=last:last=a["turnMs"];rounds.append(last/1000)
        if disk<floor:why=f"disk {disk:.1f} GiB";raise SystemExit(why)
        if danger and time.time()-danger>=60:why="memory danger for 60 s";raise SystemExit(why)
        if last/1000>longest:why=f"sync round {last/1000:.0f} s";raise SystemExit(why)
        if a["startedMs"]!=start:why="its sync started anew";raise SystemExit(why)
        if time.time()*1000-min(a["wallMs"],m["atMs"])>3e5:why="its records are older than five minutes";raise SystemExit(why)
        if BEAT:open(BEAT,"w").write(str(time.time()))
        if time.time()-told>300:told=time.time();say("units",units,"others",others,"disk",round(disk,1),"available",m["host"]["availableMegabytes"],"swap",m["host"]["swapUsedMegabytes"],m["level"],"left",a["total"]-a["done"],"rounds s",[round(x) for x in rounds[-12:]])
    else:why="the agreed end"
finally:
    if why is not None:
        say("CLOSING:",why)
        for _ in range(20):
            if mark() is not None or run(closing(why)):break
            time.sleep(3)

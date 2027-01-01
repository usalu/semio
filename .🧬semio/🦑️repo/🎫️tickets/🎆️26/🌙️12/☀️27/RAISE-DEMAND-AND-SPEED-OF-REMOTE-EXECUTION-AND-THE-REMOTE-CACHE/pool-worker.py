"""🧺️ Lets one calm machine take pieces from the common pool, one after the other, and lends it for compile units while the pool has nothing for it. A piece needs its own room (`room` GiB above the floor of the machine), not one limit for all. A piece that never began or was ended at a limit goes back to the pool for another machine, four tries at most. The machine's own people go first: nothing begins while somebody waits there, a running piece ends after two minutes of waiting. Before and after every piece the machine's own sync must have the same start time (and, on the machines in STILL, the same sent log); otherwise this machine takes nothing more.
Pool: rce-logs/20261231/pool.jsonl, a line {"id","folder","workspace","packages","action","kind"?,"target"?,"seconds"?,"memory"?,"room"?,"rank"?,"only"? [machines],"extra"?}; smaller rank first. Usage, from the checkout root on the hub: python3 -I pool-worker.py <machine> <hours> [nolend]"""
import fcntl,json,os,signal,subprocess,sys,time
W,hours=sys.argv[1],float(sys.argv[2]);LEND="nolend" not in sys.argv;S=os.path.expanduser("~/.local/share/semio/");H=S+"rce-watch/";R=S+"rce-logs/20261231/";B=f"/Users/Shared/semio-store/v1/origins/{W}/";end=time.time()+hours*3600
FLOOR={"g1-m17":15,"g1-m22":15}.get(W,8);STILL=W in("g1-m17","g1-m22");P=R+"pool.jsonl";T=R+"pool-taken.jsonl";Q=R+f"queue-{W}.jsonl"
say=lambda *a:print(time.strftime("%T"),W,*a,flush=True,file=sys.stderr);load=lambda n:json.load(open(B+n+".json"));rows=lambda p:[json.loads(l) for l in open(p,encoding="utf8") if l.strip()] if os.path.exists(p) else []
def add(p,r):
    with open(p,"a",encoding="utf8") as f:f.write(json.dumps(r,ensure_ascii=False)+"\n")
def sync():
    a,h=load("activity"),load("head");return [a["startedMs"]]+([h["segment"],h["events"],h["hlc"]] if STILL else [])
def calm():
    m,w=load("memory"),load("waiters");now=time.time()*1000;h=m["host"]
    if load("promoted").get("behindSinceMs") and now-load("promoted")["behindSinceMs"]>600000 or load("ready").get("state")!="ready":return None
    if max(now-m["atMs"],now-w["atMs"])>180000 or m["level"]!="calm" or m["hold"] or w["count"]:return None
    return h["swapVolumeFreeMegabytes"]/1024,w["grantableMegabytes"]+sum(x["bookedMegabytes"] for x in load("grants")["top"] if x["priority"]=="lent")
def pick(claim):
    c=calm()
    if not c:return None
    with open(R+"pool.lock","a") as lock:
        fcntl.flock(lock,fcntl.LOCK_EX);t=rows(T);open_=[x for x in rows(P) if (l:=[y for y in t if y["id"]==x["id"]])==[] or l[-1]["state"]=="back" and len([y for y in l if y["state"]=="taken"])<4 and W not in {y["by"] for y in l[-1:]}]
        for x in sorted(open_,key=lambda x:x.get("rank",5)):
            if W in x.get("only",[W]) and c[0]>=FLOOR+x.get("room",3) and c[1]>=x.get("memory",2560):
                if claim:add(T,{"id":x["id"],"state":"taken","by":W,"at":time.time()})
                return x
def lender():
    r=subprocess.run(["pgrep","-f",f"rce-watch/stay-lent.sh {W} "],capture_output=True,text=True).stdout.split();return [int(p) for p in r]
def unlend():
    for p in lender():
        if "stay-lent.sh "+W+" " in subprocess.run(["ps","-o","command=","-p",str(p)],capture_output=True,text=True).stdout:os.kill(p,signal.SIGTERM)
    k=R+f"stay-lent-{W}.pid";os.path.exists(k) and os.remove(k);t=time.time()
    while time.time()-t<90:
        l=[x.split(None,1) for x in subprocess.run(["ps","-axo","pid=,command="],capture_output=True,text=True).stdout.split("\n") if f"lend-for-units.py {W} " in x and "start-apart.py" not in x]
        if not l:return
        if len(l)==1:os.kill(int(l[0][0]),signal.SIGTERM)
        time.sleep(2)
def relend():
    if LEND and not lender():subprocess.run([sys.executable,"-I",H+"start-apart.py",R+f"stay-lent-{W}.out","sh",H+"stay-lent.sh",W,"12"],capture_output=True);say("lent for units while the pool has nothing")
def runner():
    l=[x.split(None,6) for x in subprocess.run(["ps","-axo","pid=,lstart=,command="],capture_output=True,text=True).stdout.split("\n") if f"rce-watch/job-queue.py {W} " in x and "MacOS/Python -I" in x]
    if l and time.mktime(time.strptime(" ".join(l[0][2:6]),"%b %d %H:%M:%S %Y"))>os.path.getmtime(H+"job-queue.py"):return
    for x in l:os.kill(int(x[0]),signal.SIGTERM)
    subprocess.run([sys.executable,"-I",H+"start-apart.py",R+f"queue-{W}.err","sh",H+"queue-start.sh",W],capture_output=True);say("fresh queue runner")
def finish(x,i):
    while not (r:=next((y for y in rows(Q.replace(".jsonl",".results.jsonl")) if y["id"]==i),None)):time.sleep(2)
    ran=r.get("from") and not r.get("limited") and not r.get("stalled") and not (r["exit"] and (r.get("seconds") or 0)>=x.get("seconds",1200)-30);add(T,{"id":x["id"],"state":"done" if ran else "back","by":W,"at":time.time(),"exit":r["exit"],"seconds":r.get("seconds"),"job":i});say(x["id"],"exit",r["exit"],r.get("seconds"),"s","" if ran else "BACK to the pool: "+str(r.get("limited") or r.get("stalled") or r.get("why") or r.get("from") and "its time limit" or r.get("machine"))[:200])
def bye(*_):relend();sys.exit(0)
signal.signal(signal.SIGTERM,bye);born=os.path.getmtime(__file__);was=sync();nothing=time.time();n=0;say("begins, floor",FLOOR,"GiB, sync",was)
for x in rows(P):
    l=[y for y in rows(T) if y["id"]==x["id"]]
    if l and l[-1]["state"]=="taken" and l[-1]["by"]==W:say("goes on with",x["id"]);finish(x,f"{x['id']}@{W[3:]}.{len([y for y in l if y['state']=='taken'])}")
while time.time()<end:
    if os.path.getmtime(__file__)!=born:say("takes its new text");os.execv(sys.executable,[sys.executable,"-I",*sys.argv])
    try:
        if sync()[0]!=was[0] or STILL and sync()!=was:say("ATTENTION: its own sync is not the noted one",sync(),"nothing more goes there");sys.exit(1)
        x=pick(False)
    except (OSError,ValueError,KeyError) as e:say("unreadable:",e);time.sleep(20);continue
    if x is None:
        if time.time()-nothing>45:relend()
        time.sleep(10);continue
    unlend();runner();x=pick(True)
    if x is None:continue
    n+=1;i=x["id"]+("" if n<1 else f"@{W[3:]}");taken=len([y for y in rows(T) if y["id"]==x["id"] and y["state"]=="taken"]);i+=f".{taken}";src=x["folder"] if os.path.isabs(x["folder"]) or len(x["folder"])==64 else S+x["folder"]
    add(Q,{"id":i,"pool":True,"memory":x.get("memory",2560),"first":FLOOR+x.get("room",3),"last":FLOOR,"seconds":x.get("seconds",1200),"words":["--platform=darwin-arm64","--source="+src,"--action="+x["action"],"--configuration="+x.get("configuration","prototype"),*([x["kind"]] if x.get("kind") else []),*(["--target="+x["target"]] if x.get("target") else []),*x.get("extra",[]),"--packages="+x["packages"],f"--output={S}{i}-out",x["workspace"]]});say("takes",x["id"],"try",taken)
    finish(x,i);nothing=time.time()
bye()

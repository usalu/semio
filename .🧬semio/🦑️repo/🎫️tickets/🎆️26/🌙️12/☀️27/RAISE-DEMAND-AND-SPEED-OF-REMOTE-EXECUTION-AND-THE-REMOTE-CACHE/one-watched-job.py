"""👁️ Sends ONE job to a machine that carries no drain mark and watches it by the published records. Starts only when nobody waits there, no other job of this hub runs there, memory is calm with <MB> grantable and the disk has <start GiB>, in two readings 20 s apart; gives up after <minutes>. While the job runs: below <stop GiB>, or memory not calm in three readings 5 s apart, or records older than five minutes in all of them, or a request of the machine's own (not lent work) that has waited for two minutes, the command is asked to stop and the job is cancelled at the scheduler, and it is said whether it is really gone. Two starts of this program for one machine exclude each other from the first to the last second (a lock file on the hub): a job reaches the scheduler only 75 to 95 s after its command has started, and on 31 December, 05:24, two commands ran for g1-m21 in that gap. A refusal for too many attached images (`attaches`) ends the command in under a minute; it is told in words. Touches no mark and no class. The job is found as the new one that this hub pinned to the machine. Usage, from the checkout root on the hub: python3 -I one-watched-job.py <machine> <MB> <start GiB> <stop GiB> <minutes> <log> [--dry-run] -- <command…>; exit: the command's, 3 not started, 5 ended by a limit. While a job runs and the machine's agent has got new code, the agent waits for the job and its children, which write the records, are already stopped (g1-m18, 31 December, 15:48 to 15:54): records older than five minutes then end the job only when the worker has not been seen by the hub's scheduler for two minutes either; the machine's own memory guard and gate go on watching there."""
import fcntl,json,os,signal,subprocess,sys,time
c=sys.argv.index("--");W,need,first,last,minutes,log=sys.argv[1],int(sys.argv[2]),float(sys.argv[3]),float(sys.argv[4]),float(sys.argv[5]),sys.argv[6];dry="--dry-run" in sys.argv[7:c];command=sys.argv[c+1:];B=f"/Users/Shared/semio-store/v1/origins/{W}/";OPS=".cache/f/sidecars/build-scheduler.operations.json";os.environ["SEMIO_REPO_SELF_REINSTALL"]="off"
load=lambda p:json.load(open(p))
own=lambda:max((r['waitingSeconds'] for r in load(B+'waiters.json')['longest'] if r['priority']!='lent'),default=0)
def say(*w):
    l=time.strftime("%Y-%m-%dT%H:%M:%S ")+" ".join(map(str,w));print(l,flush=True);open(log,"a").write(l+"\n")
asked=[0,False]
def silent():
    """Whether the hub's scheduler has not seen the worker for two minutes; asked once a minute, an unread answer keeps the last one."""
    if time.time()-asked[0]<60:return asked[1]
    asked[0]=time.time()
    try:
        t=subprocess.run(["repo","--language=en","remote-execution","status"],capture_output=True,text=True,timeout=40).stdout;stack=[json.loads(t[t.index("{"):])];seen=[]
        while stack:
            o=stack.pop()
            if isinstance(o,dict):
                if o.get("origin")==W and "lastSeenSeconds" in o:seen.append(o["lastSeenSeconds"])
                stack.extend(o.values())
            elif isinstance(o,list):stack.extend(o)
        asked[1]=not seen or min(seen)>120;say("records old, the worker was seen by the scheduler",min(seen) if seen else "never","s ago")
    except (ValueError,subprocess.TimeoutExpired):pass
    return asked[1]
def ours():return {r["id"] for r in load(OPS)["operations"] if r.get("requester")=="g1-server" and any(p["name"]=="semio-pin" and p["value"]==W for p in r["platform"])}
def look():
    h,m,w=load(B+"host.json"),load(B+"memory.json"),load(B+"waiters.json");now=time.time()*1000
    return h["disk"]["freeBytes"]/2**30,m["level"],bool(m["hold"]),m["host"]["availableMegabytes"],w["grantableMegabytes"],w["count"],max(now-h["atMs"],now-m["atMs"],now-w["atMs"])/1000
if "--passed" not in sys.argv[7:c] and any(r["origin"]==W and r["untilMs"]>time.time()*1000 for r in load(".cache/f/sidecars/build-scheduler.drain.json")["rows"]):say("not started:",W,"carries a mark, this program is not for it");sys.exit(3)
turn=open(os.path.expanduser(f"~/.local/share/semio/hub-slots/one-job-{W}.lock"),"a");end=time.time()+60*minutes;good=0;told=0
def alone():
    try:fcntl.flock(turn,fcntl.LOCK_EX|fcntl.LOCK_NB);return True
    except OSError:return False
while good<2:
    try:
        disk,level,hold,free,grant,wait,old=look();why=[x for x,b in((f"disk {disk:.1f} GiB",disk<first),("memory "+level,level!="calm" or hold),(f"{grant} MB grantable",grant<need),(f"{wait} waiting",wait),(f"records {old:.0f} s old",old>600),("another job of ours runs there",bool(ours())),("another command of ours for this machine runs on the hub",not alone())) if b]
        code=load(B+"sidecar-code.json");agent=code["roles"]["agent"];age=time.time()-code["atMs"]/1000
        if "--short" not in sys.argv[7:c] and (agent["running"]!=agent["disk"] or agent.get("staleSinceMs")):why.append("the agent has not taken its new text yet")
        if age>240:why.append(f"code record {age:.0f} s old")
    except (OSError,ValueError,KeyError) as e:why=[f"unreadable: {e}"]
    good=0 if why else good+1
    if time.time()-told>300 and why:told=time.time();say("waits:","; ".join(why))
    if dry:say("dry run:","would wait: "+"; ".join(why) if why else "free");sys.exit(0)
    if good<2:
        if time.time()>end:say("not started within",minutes,"minutes");sys.exit(3)
        time.sleep(4 if "--quick" in sys.argv[7:c] else 20)
known=ours();child=subprocess.Popen(command,start_new_session=True,close_fds=True);began=time.time();say("started, disk",round(disk,1),"available",free,"grantable",grant);job=None;bad=0;halted=None;low=free
def stop(why):
    global halted
    if halted:return
    halted=why;say("LIMIT:",why,"| the command is asked to stop")
    try:os.killpg(child.pid,signal.SIGINT)
    except (PermissionError,ProcessLookupError):say("the command was already over")
    for i in {job} if job else ours()-known:
        r=subprocess.run(["repo","--language=en","remote-execution","cancel",i],capture_output=True,text=True,timeout=90);t=time.time()+180
        while i in ours() and time.time()<t:time.sleep(3)
        say("job",i,"cancel exit",r.returncode,"| gone" if i not in ours() else "| STILL THERE after 3 minutes")
def leave(n,_):stop(f"signal {n}")
for n in(signal.SIGTERM,signal.SIGHUP,signal.SIGINT):signal.signal(n,leave)
queued=None
while child.poll() is None:
    time.sleep(5)
    try:
        if job is None and ours()-known:job=sorted(ours()-known)[0];say("job",job,"after",round(time.time()-began),"s")
        disk,level,hold,free,_,_,old=look();low=min(low,free);bad=bad+1 if disk<last or (old<=300 and level!="calm") or (old>300 and silent()) else 0
    except (OSError,ValueError,KeyError):bad+=1
    try:asked_for=own()
    except (OSError,ValueError,KeyError):asked_for=0
    queued=(queued or time.time()) if asked_for else None;waits=round(min(asked_for,time.time()-queued)) if queued else 0
    if waits>=120:stop(f"a request of the machine's own has waited for {waits} s")
    if bad>=3:stop(f"disk {disk:.1f} GiB, memory {level}, records {old:.0f} s old")
    if halted and time.time()-began>0 and child.poll() is None:
        try:child.wait(120)
        except subprocess.TimeoutExpired:os.killpg(child.pid,signal.SIGKILL)
say("ended",child.returncode,"after",round(time.time()-began),"s | lowest available",low,"MB | disk now",round(disk,1),"GiB");sys.exit(5 if halted else child.returncode)

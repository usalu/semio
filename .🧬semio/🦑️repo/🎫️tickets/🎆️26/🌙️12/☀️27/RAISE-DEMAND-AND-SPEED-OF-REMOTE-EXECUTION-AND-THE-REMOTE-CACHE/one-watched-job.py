"""👁️ Sends ONE job to a machine that carries no drain mark and watches it by the published records. Starts only when nobody waits there, no other job of this hub runs there, memory is calm with <MB> grantable and the disk has <start GiB>, in two readings 20 s apart; gives up after <minutes>. While the job runs: below <stop GiB>, or memory not calm in three readings 5 s apart, or records older than five minutes in all of them, or a request of the machine's own (not lent work) that has waited for two minutes, the command is asked to stop and the job is cancelled at the scheduler, and it is said whether it is really gone. Two starts of this program for one machine exclude each other from the first to the last second (a lock file on the hub): a job reaches the scheduler only 75 to 95 s after its command has started, and on 31 December, 05:24, two commands ran for g1-m21 in that gap. A refusal for too many attached images (`attaches`) ends the command in under a minute; it is told in words. Touches no mark and no class. The job is found as the new one that this hub pinned to the machine. Usage, from the checkout root on the hub: python3 -I one-watched-job.py <machine> <MB> <start GiB> <stop GiB> <minutes> <log> [--dry-run] -- <command…>; exit: the command's, 3 not started, 5 ended by a limit."""
import fcntl,json,os,signal,subprocess,sys,time
c=sys.argv.index("--");W,need,first,last,minutes,log=sys.argv[1],int(sys.argv[2]),float(sys.argv[3]),float(sys.argv[4]),float(sys.argv[5]),sys.argv[6];dry="--dry-run" in sys.argv[7:c];command=sys.argv[c+1:];B=f"/Users/Shared/semio-store/v1/origins/{W}/";OPS=".cache/f/sidecars/build-scheduler.operations.json";os.environ["SEMIO_REPO_SELF_REINSTALL"]="off"
load=lambda p:json.load(open(p))
own=lambda:max((r['waitingSeconds'] for r in load(B+'waiters.json')['longest'] if r['priority']!='lent'),default=0)
def say(*w):
    l=time.strftime("%Y-%m-%dT%H:%M:%S ")+" ".join(map(str,w));print(l,flush=True);open(log,"a").write(l+"\n")
def ours():return {r["id"] for r in load(OPS)["operations"] if r.get("requester")=="g1-server" and any(p["name"]=="semio-pin" and p["value"]==W for p in r["platform"])}
def look():
    h,m,w=load(B+"host.json"),load(B+"memory.json"),load(B+"waiters.json");now=time.time()*1000
    return h["disk"]["freeBytes"]/2**30,m["level"],bool(m["hold"]),m["host"]["availableMegabytes"],w["grantableMegabytes"],w["count"],max(now-h["atMs"],now-m["atMs"],now-w["atMs"])/1000
if any(r["origin"]==W and r["untilMs"]>time.time()*1000 for r in load(".cache/f/sidecars/build-scheduler.drain.json")["rows"]):say("not started:",W,"carries a mark, this program is not for it");sys.exit(3)
turn=open(os.path.expanduser(f"~/.local/share/semio/hub-slots/one-job-{W}.lock"),"a");end=time.time()+60*minutes;good=0;told=0
def alone():
    try:fcntl.flock(turn,fcntl.LOCK_EX|fcntl.LOCK_NB);return True
    except OSError:return False
while good<2:
    try:
        disk,level,hold,free,grant,wait,old=look();why=[x for x,b in((f"disk {disk:.1f} GiB",disk<first),("memory "+level,level!="calm" or hold),(f"{grant} MB grantable",grant<need),(f"{wait} waiting",wait),(f"records {old:.0f} s old",old>600),("another job of ours runs there",bool(ours())),("another command of ours for this machine runs on the hub",not alone())) if b]
    except (OSError,ValueError,KeyError) as e:why=[f"unreadable: {e}"]
    good=0 if why else good+1
    if time.time()-told>300 and why:told=time.time();say("waits:","; ".join(why))
    if dry:say("dry run:","would wait: "+"; ".join(why) if why else "free");sys.exit(0)
    if good<2:
        if time.time()>end:say("not started within",minutes,"minutes");sys.exit(3)
        time.sleep(20)
known=ours();child=subprocess.Popen(command,start_new_session=True,close_fds=True);began=time.time();say("started, disk",round(disk,1),"available",free,"grantable",grant);job=None;bad=0;halted=None;low=free
def stop(why):
    global halted
    if halted:return
    halted=why;say("LIMIT:",why,"| the command is asked to stop");os.killpg(child.pid,signal.SIGINT)
    for i in {job} if job else ours()-known:
        r=subprocess.run(["repo","--language=en","remote-execution","cancel",i],capture_output=True,text=True,timeout=90);t=time.time()+180
        while i in ours() and time.time()<t:time.sleep(3)
        say("job",i,"cancel exit",r.returncode,"| gone" if i not in ours() else "| STILL THERE after 3 minutes")
def leave(n,_):stop(f"signal {n}")
for n in(signal.SIGTERM,signal.SIGHUP,signal.SIGINT):signal.signal(n,leave)
while child.poll() is None:
    time.sleep(5)
    try:
        if job is None and ours()-known:job=sorted(ours()-known)[0];say("job",job,"after",round(time.time()-began),"s")
        disk,level,hold,free,_,_,old=look();low=min(low,free);bad=bad+1 if disk<last or level!="calm" or old>300 else 0
    except (OSError,ValueError,KeyError):bad+=1
    try:waits=own()
    except (OSError,ValueError,KeyError):waits=0
    if waits>=120:stop(f"a request of the machine's own has waited for {waits} s")
    if bad>=3:stop(f"disk {disk:.1f} GiB, memory {level}, records {old:.0f} s old")
    if halted and time.time()-began>0 and child.poll() is None:
        try:child.wait(120)
        except subprocess.TimeoutExpired:os.killpg(child.pid,signal.SIGKILL)
say("ended",child.returncode,"after",round(time.time()-began),"s | lowest available",low,"MB | disk now",round(disk,1),"GiB");sys.exit(5 if halted else child.returncode)

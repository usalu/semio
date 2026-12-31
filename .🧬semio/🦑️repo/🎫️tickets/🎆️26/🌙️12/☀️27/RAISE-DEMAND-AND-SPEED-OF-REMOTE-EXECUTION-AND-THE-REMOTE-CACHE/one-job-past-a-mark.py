"""🎟️ Lets ONE pinned job past the drain mark of one machine, run on the hub from the checkout root. Lifts the mark, starts the command, sets the same mark back (reason, end, setter) as soon as a job pinned to that machine by this hub runs there, 45 seconds at most (a source that is still to be sent does not fit in: send it before, by a call that the mark refuses; 31 December, 04:02, 68 s open and ten foreign jobs in), and names every other job that got in. The scheduler reads the marks every 3 seconds, hence the wait of 4 after the mark is back; the command starts at once when the mark comes off, since each one needs more than 10 s before its job arrives (seen four times on 30 December), and every second open lets other machines' units take the memory. A guard process sets the mark back if this program dies. The running job finishes under the closed mark. With `--class=` it also opens that held class on this one machine alone, by a row that ends by itself after 4 minutes and is taken back together with the mark; without it no class is opened.
`--lift-after=` starts the command first and lifts the mark that many seconds later, for a command that needs time before it submits its job (`cargo carried` with a source already sent: 38 s on 30 December); a job submitted sooner is turned away and nothing has run, which happened twice at 22:59 and 23:00 (under 20 s that time): a fixed wait is a guess, so nothing uses this now.
Starting the command under the mark and pausing it just before it submits does not work: "preparing here: starting" reaches the log in the same second in which the job reaches the scheduler (31 December, 02:16, 02:17, 02:20, three refusals on g1-m17); the plain order had the mark off for 8 s on g1-m18 at 02:08.
Two starts for one machine exclude each other by a lock file on the hub, shared with one-watched-job.py.
Start only with the main session's word for this machine and this job.
While the job runs, the command is asked to stop (SIGINT) and the job is cancelled at the scheduler (a stopped command alone left its job compiling for three minutes on g1-m18, 31 December, 02:11) when a request of the machine's own has waited for two minutes, or when the disk is below 12 GiB (or below `--disk=`, if that is less) or memory has left calm in three readings 5 s apart.
Starts only with 20 GiB of free disk (`--disk=` lowers that for a job that builds nothing, only on the word of the main session: 30 December, about 22:14, installed-repo test on g1-m18), 4 GB of available memory, calm memory, records younger than 3 minutes and the sync process named by its start in SYNC_STARTED.
`--own-wait=` sets how many seconds a request of the machine's own may wait (0: the job ends at the first one, and nothing starts while work of the machine's own runs or waits there; a grant older than six hours counts as a standing service while the machine's load stays below 0.4 per core, g1-m18 has held one for six days; the resident graph service never counts); `--most=` ends the job that many seconds after the start (both 31 December, 13:40, for the proof on g1-m10).
g1-m17 (29 GiB) and g1-m10 (26 GiB) have a limit of their own, for the start and while the job runs; `--disk=` does not lower it (word of the main session, 31 December).
`--window=` keeps the mark off for up to that many seconds until the job is there (45 without it, 90 at most; only on the word of the main session: 31 December, 14:40, for the one tiny job about the cache on g1-m10, the hub's load above 100).
Usage: SYNC_STARTED=<ms> python3 -I one-job-past-a-mark.py <origin> <log> [--class=test-file] [--disk=5] [--lift-after=20] [--own-wait=0] [--most=300] [--dry-run] -- <command…>; exit: the command's, 3 not started, 4 the mark could not be set back, 5 no job ran within 45 s; a job that arrives up to 20 s after that is cancelled."""
import fcntl,glob,json,os,signal,subprocess,sys,time
os.environ["SEMIO_REPO_SELF_REINSTALL"]="off"
least_of=lambda words:next((int(w.split("=",1)[1]) for w in words if w.startswith("--disk=")),20)
cut=sys.argv.index("--");number=lambda name,other:next((int(w.split("=",1)[1]) for w in sys.argv[3:cut] if w.startswith(name)),other);ownwait=number("--own-wait=",120);most=number("--most=",14400);window=min(90,number("--window=",45));origin,log=sys.argv[1:3];dry="--dry-run" in sys.argv[3:cut];least=next((int(w.split("=",1)[1]) for w in sys.argv[3:cut] if w.startswith("--disk=")),20);least_there={"g1-m17":29,"g1-m10":26}.get(origin);least=least if least_there is None else max(least,least_there);stopbelow=min(12,least_of(sys.argv[3:cut])) if least_there is None else least_there;late=next((int(w.split("=",1)[1]) for w in sys.argv[3:cut] if w.startswith("--lift-after=")),0);klass=next((w.split("=",1)[1] for w in sys.argv[3:cut] if w.startswith("--class=")),None);command=sys.argv[cut+1:]
ENTRY="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🏃️entry/🟦️.ts";BUN=sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))[0]
MARKS=".cache/f/sidecars/build-scheduler.drain.json";OPS=".cache/f/sidecars/build-scheduler.operations.json"
out=open(log,"a")
def say(*w):
    line=" ".join([time.strftime("%Y-%m-%dT%H:%M:%S"),*map(str,w)]);print(line,flush=True);out.write(line+"\n");out.flush()
def mark():return next((r for r in json.load(open(MARKS))["rows"] if r["origin"]==origin and r["untilMs"]>time.time()*1000),None)
def there():return [r for r in json.load(open(OPS))["operations"] if (r.get("worker")or{}).get("origin")==origin]
pinned=lambda r:r.get("requester")=="g1-server" and any(p["name"]=="semio-pin" and p["value"]==origin for p in r["platform"])
def opened():return klass is not None and any(r["origin"]==f"open.{klass}.{origin}" and r["untilMs"]>time.time()*1000 for r in json.load(open(MARKS))["rows"])
was=mark()
if (was is None and klass is None) or not command or opened():say("not started: no mark on",origin,", no command, or the class is open there already");sys.exit(3)
if was is None:say(origin,"carries no mark now; only the class is opened there")
BACK=[] if was is None else [BUN,ENTRY,"drain","set",origin,f"--reason={was['reason']}",f"--until={time.strftime('%Y-%m-%dT%H:%M:%SZ',time.gmtime(was['untilMs']/1000))}",f"--by={was['setBy']}","--language=en"]
GUARD="""import json,os,subprocess,sys,time
pid,marks,origin,back=int(sys.argv[1]),sys.argv[2],sys.argv[3],json.loads(sys.argv[4])
def alive():
    try:os.kill(pid,0);return True
    except OSError:return False
while alive():time.sleep(1)
if not any(r["origin"]==origin and r["untilMs"]>time.time()*1000 for r in json.load(open(marks))["rows"]):subprocess.run(back,timeout=60)
"""
def limits():
    """Free disk, available memory, level and the start of the sync process, from the machine's own records; what is missing or older than 3 minutes is a reason not to start."""
    base=f"/Users/Shared/semio-store/v1/origins/{origin}/";load=lambda n:json.load(open(base+n));perCore=lambda:float(subprocess.run([os.path.expanduser("~/.local/bin/bun"),os.path.dirname(os.path.abspath(__file__))+"/host-load.ts",origin],capture_output=True,text=True,timeout=30).stdout.strip() or 9);now=time.time()*1000
    try:host,memory,sync=load("host.json"),load("memory.json"),load("activity.json")
    except (OSError,ValueError) as e:return [f"record unreadable: {e}"]
    disk=host["disk"]["freeBytes"]/2**30;free=memory["host"]["availableMegabytes"];why=[]
    say(f"disk {disk:.1f} GiB, available {free} MB, level {memory['level']}, hold {memory['hold']}, sync started {sync['startedMs']}")
    for name,at in(("host",host["atMs"]),("memory",memory["atMs"]),("activity",sync["wallMs"])):
        if now-at>(600000 if name=="host" and disk>=30 else 180000):why.append(f"{name} record is {int((now-at)/1000)} s old")
    if disk<least:why.append(f"less than {least} GiB of free disk")
    if free<4096:why.append("less than 4 GB of available memory")
    if memory["level"]!="calm" or memory["hold"]:why.append("memory is not calm")
    if ownwait==0:
        try:
            if own() or any(g["priority"]!="lent" and g["operation"]!="interactive-service" and g["ownerAlive"] and (g["ageSeconds"]<21600 or perCore()>=0.4) for g in load("grants.json")["top"]):why.append("work of the machine's own runs or waits there")
        except (OSError,ValueError,KeyError) as e:why.append(f"its own work cannot be read: {e}")
    if str(sync["startedMs"])!=os.environ.get("SYNC_STARTED"):why.append("the sync process is not the one named in SYNC_STARTED")
    return why
def look(ours):
    """Notes every new job there; the first new one of this hub that is pinned to the machine is ours, also when it arrives after the mark is back (31 December, 05:20:41, g1-m17: such a job ran on with nobody watching it)."""
    for r in there():
        if r["id"] in known:continue
        known.add(r["id"])
        if ours is None and pinned(r):ours=r["id"];say("job",ours,"runs on",origin,"MB",r.get("peakMegabytes"))
        else:say("ANOTHER JOB got in:",r["id"],r.get("requester"),"pinned" if pinned(r) else "")
    return ours
def own():
    try:return max((max(1,r["waitingSeconds"]) for r in json.load(open(f"/Users/Shared/semio-store/v1/origins/{origin}/waiters.json"))["longest"] if r["priority"]!="lent"),default=0)
    except (OSError,ValueError,KeyError):return 0
def cancel():
    if job is None:return
    r=subprocess.run(["repo","--language=en","remote-execution","cancel",job],capture_output=True,text=True,timeout=90);left=lambda:any(x["id"]==job for x in there());end=time.time()+180
    while left() and time.time()<end:time.sleep(3)
    say("job cancelled, gone from",origin if not left() else "NOWHERE: STILL THERE after 3 minutes","| exit",r.returncode)
def close():
    for _ in range(5):
        if was is not None and mark() is None:subprocess.run(BACK,capture_output=True,text=True,timeout=60)
        if opened():subprocess.run([BUN,ENTRY,"drain","clear",origin,f"--only={klass}","--language=en"],capture_output=True,text=True,timeout=60)
        if (was is None or mark() is not None) and not opened():return True
        time.sleep(1)
    return False
def stop(n,_):raise SystemExit(f"signal {n}")
for n in(signal.SIGTERM,signal.SIGINT,signal.SIGHUP):signal.signal(n,stop)
known={r["id"] for r in there()};say("mark:",was["reason"] if was else "none","| jobs there now:",len(known))
why=limits()
if why:say("not started:","; ".join(why));sys.exit(3)
turn=open(os.path.expanduser(f"~/.local/share/semio/hub-slots/one-job-{origin}.lock"),"a")
try:fcntl.flock(turn,fcntl.LOCK_EX|fcntl.LOCK_NB)
except OSError:say("not started: another command of ours for",origin,"runs on the hub");sys.exit(3)
if dry:say("would lift, run",command,"and set back with",BACK[2:]);sys.exit(0)
child=None;job=None;shut=False
try:
    if was is not None:subprocess.Popen([sys.executable,"-I","-c",GUARD,str(os.getpid()),MARKS,origin,json.dumps(BACK)],start_new_session=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    if late:
        say("command started, the mark comes off in",late,"s");child=subprocess.Popen(command,stdout=open(log+".out","w"),stderr=subprocess.STDOUT,start_new_session=True);time.sleep(late)
        if child.poll() is not None:say("the command ended before the mark came off:",child.returncode);shut=True;sys.exit(child.returncode if child.returncode>0 else 5)
    if klass is not None:
        row=subprocess.run([BUN,ENTRY,"drain","open",origin,f"--only={klass}","--reason=one named job, word of the main session","--for=4m","--by=remote-cache-exec","--language=en"],capture_output=True,text=True,timeout=60)
        if row.returncode or not opened():say("class not opened",(row.stdout+row.stderr)[-200:]);sys.exit(3)
        say("class",klass,"open on",origin,"only, ends by itself after 4 minutes")
    lift=subprocess.run([BUN,ENTRY,"drain","clear",origin,"--language=en"],capture_output=True,text=True,timeout=60) if was is not None else None
    if lift is not None and (lift.returncode or mark() is not None):say("not lifted",(lift.stdout+lift.stderr)[-200:]);sys.exit(3)
    if was is not None:say("lifted")
    if not late:child=subprocess.Popen(command,stdout=open(log+".out","w"),stderr=subprocess.STDOUT,start_new_session=True)
    end=time.time()+window
    while child.poll() is None and job is None and time.time()<end:
        job=look(job);time.sleep(.5)
    shut=close();say(("mark is back" if was is not None else "class is shut again") if shut else "ATTENTION: THE MARK IS NOT BACK");time.sleep(4)
    job=look(job)
    if job is None and child.poll() is None:say(f"no job ran within {window} s, the command is stopped");sys.exit(5)
    bad=0;halted=False;since=time.time()
    while child.poll() is None:
        time.sleep(5)
        try:h=json.load(open(f"/Users/Shared/semio-store/v1/origins/{origin}/host.json"));m=json.load(open(f"/Users/Shared/semio-store/v1/origins/{origin}/memory.json"));bad=bad+1 if h["disk"]["freeBytes"]/2**30<stopbelow or m["level"]!="calm" else 0
        except (OSError,ValueError,KeyError):continue
        if (bad>=3 or own()>=max(1,ownwait) or time.time()-since>=most) and not halted:halted=True;say(f"LIMIT: disk {h['disk']['freeBytes']/2**30:.1f} GiB, level {m['level']}, own requests waiting {own()} s, running {int(time.time()-since)} s; asking the command to stop and cancelling the job at the scheduler");os.killpg(child.pid,signal.SIGINT);cancel()
    code=child.returncode if child.returncode>=0 else 128-child.returncode;say("command ended",code);say("afterwards:","; ".join(limits()) or "all limits kept");sys.exit(code if shut else 4)
finally:
    if child is not None and child.poll() is None:
        os.killpg(child.pid,signal.SIGINT)
        late_end=time.time()+20
        while job is None and time.time()<late_end:job=look(job);time.sleep(1)
        cancel()
        try:child.wait(60)
        except subprocess.TimeoutExpired:os.killpg(child.pid,signal.SIGKILL)
    if not shut and not close():say("ATTENTION: THE MARK IS NOT BACK")

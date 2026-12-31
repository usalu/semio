"""🎟️ Runs ONE pinned job on a machine that carries a drain mark, on the hub from the checkout root, without lifting the mark: asks the scheduler for a one-job pass (`drain pass`), starts the command with the token in its environment (`SEMIO_DRAIN_PASS`, read by the client of remote operations) and watches the one job the pass let in. The command must be a remote operation tied to that machine (`--on <origin>`); nothing else gets through, and class marks and the worker's admission checks stay in force. The pass ends by itself (`--for=`, 5 minutes unless said, 10 at most, never past the mark) and is taken back at the end when nobody used it. With `--class=` it also opens that held class on this one machine alone, by a row that ends by itself after as long as the pass.
Start only with the main session's word for this machine and this job.
While the job runs, the command is asked to stop (SIGINT) and the job is cancelled at the scheduler when a request of the machine's own has waited for two minutes, or when the disk is below 12 GiB (or below `--disk=`, if that is less) or memory has left calm in three readings 5 s apart.
Starts only with 20 GiB of free disk (`--disk=` lowers that for a job that builds nothing, only on the word of the main session), 4 GB of available memory, calm memory, records younger than 3 minutes and the sync process named by its start in SYNC_STARTED. Two starts for one machine exclude each other by the lock file shared with one-job-past-a-mark.py and one-watched-job.py.
Usage: SYNC_STARTED=<ms> python3 -I one-named-job.py <origin> <log> [--for=5] [--class=test-file] [--disk=5] [--reason=<text>] [--dry-run] -- <command…>; exit: the command's, 3 not started, 5 the pass let no job in."""
import fcntl,glob,hashlib,json,os,re,signal,subprocess,sys,time
os.environ["SEMIO_REPO_SELF_REINSTALL"]="off"
cut=sys.argv.index("--");origin,log=sys.argv[1:3];command=sys.argv[cut+1:];options=sys.argv[3:cut]
option=lambda name,otherwise:next((w.split("=",1)[1] for w in options if w.startswith(f"--{name}=")),otherwise)
dry="--dry-run" in options;least=int(option("disk",20));stopbelow=min(12,least);minutes=int(option("for",5));klass=option("class",None);reason=option("reason","one named job, word of the main session")
BASE="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution";ENTRY=BASE+"/🏃️entry/🟦️.ts";BUN=sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))[0]
MARKS=".cache/f/sidecars/build-scheduler.drain.json";OPS=".cache/f/sidecars/build-scheduler.operations.json";PASSES=".cache/f/sidecars/build-scheduler.drain.passes"
out=open(log,"a")
def say(*w):
    line=" ".join([time.strftime("%Y-%m-%dT%H:%M:%S"),*map(str,w)]);print(line,flush=True);out.write(line+"\n");out.flush()
def drain(*w):return subprocess.run([BUN,ENTRY,"drain",*w,"--language=en"],capture_output=True,text=True,timeout=60)
def rows():return [r for r in json.load(open(MARKS))["rows"] if r["untilMs"]>time.time()*1000]
def there():return [r for r in json.load(open(OPS))["operations"] if (r.get("worker")or{}).get("origin")==origin]
def opened():return klass is not None and any(r["origin"]==f"open.{klass}.{origin}" for r in rows())
def missing():
    """Why the one-job pass is not live: the code is not in the tree, or the running scheduler and the worker have not said that they read passes."""
    try:
        if not os.path.isfile(BASE+"/🗓️scheduler/🚰️drain/🎟️pass/🟦️.ts"):return "its code has not landed"
        if "schedulerDrainPassCarriedV1" not in open(BASE+"/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts").read():return "the client of remote operations does not send a pass"
        readers=json.load(open(PASSES+"/readers.json"));os.kill(readers["pid"],0)
    except (OSError,ValueError,KeyError):return "the running scheduler does not read passes; restart it with this code"
    return None if origin in readers["workers"] else f"the worker of {origin} does not read passes; restart it with this code"
def limits():
    """Free disk, available memory, level and the start of the sync process, from the machine's own records; what is missing or older than 3 minutes is a reason not to start."""
    base=f"/Users/Shared/semio-store/v1/origins/{origin}/";load=lambda n:json.load(open(base+n));now=time.time()*1000
    try:host,memory,sync=load("host.json"),load("memory.json"),load("activity.json")
    except (OSError,ValueError) as e:return [f"record unreadable: {e}"]
    disk=host["disk"]["freeBytes"]/2**30;free=memory["host"]["availableMegabytes"];why=[]
    say(f"disk {disk:.1f} GiB, available {free} MB, level {memory['level']}, hold {memory['hold']}, sync started {sync['startedMs']}")
    for name,at in(("host",host["atMs"]),("memory",memory["atMs"]),("activity",sync["wallMs"])):
        if now-at>(600000 if name=="host" and disk>=30 else 180000):why.append(f"{name} record is {int((now-at)/1000)} s old")
    if disk<least:why.append(f"less than {least} GiB of free disk")
    if free<4096:why.append("less than 4 GB of available memory")
    if memory["level"]!="calm" or memory["hold"]:why.append("memory is not calm")
    if str(sync["startedMs"])!=os.environ.get("SYNC_STARTED"):why.append("the sync process is not the one named in SYNC_STARTED")
    return why
def own():
    try:return max((r["waitingSeconds"] for r in json.load(open(f"/Users/Shared/semio-store/v1/origins/{origin}/waiters.json"))["longest"] if r["priority"]!="lent"),default=0)
    except (OSError,ValueError,KeyError):return 0
def used():
    """The id of the job the pass let in, from the scheduler's ledger."""
    try:return json.load(open(f"{PASSES}/{digest}"))["operation"]
    except (OSError,ValueError,KeyError):return None
def others():
    for r in there():
        if r["id"] not in known and r["id"]!=job:known.add(r["id"]);say("ANOTHER JOB got in:",r["id"],r.get("requester"))
def cancel():
    if job is None:return
    r=subprocess.run(["repo","--language=en","remote-execution","cancel",job],capture_output=True,text=True,timeout=90);left=lambda:any(x["id"]==job for x in there());end=time.time()+180
    while left() and time.time()<end:time.sleep(3)
    say("job cancelled, gone from",origin if not left() else "NOWHERE: STILL THERE after 3 minutes","| exit",r.returncode)
def stop(n,_):raise SystemExit(f"signal {n}")
for n in(signal.SIGTERM,signal.SIGINT,signal.SIGHUP):signal.signal(n,stop)
why=missing()
if why:say("not started: the one-job pass is not live yet:",why);sys.exit(3)
was=next((r for r in rows() if r["origin"]==origin),None)
if was is None or not command or opened():say("not started: no mark on",origin,"(then start the command directly), no command, or the class is open there already");sys.exit(3)
if not 1<=minutes<=10:say("not started: a pass lasts 1 to 10 minutes");sys.exit(3)
known={r["id"] for r in there()};say("mark:",was["reason"],"| jobs there now:",len(known))
why=limits()
if why:say("not started:","; ".join(why));sys.exit(3)
turn=open(os.path.expanduser(f"~/.local/share/semio/hub-slots/one-job-{origin}.lock"),"a")
try:fcntl.flock(turn,fcntl.LOCK_EX|fcntl.LOCK_NB)
except OSError:say("not started: another command of ours for",origin,"runs on the hub");sys.exit(3)
if dry:say(f"would ask a pass for {minutes} minutes and run",command);sys.exit(0)
child=None;job=None;digest=None;code=3
try:
    if klass is not None:
        row=drain("open",origin,f"--only={klass}",f"--reason={reason}",f"--for={minutes}m","--by=remote-cache-exec")
        if row.returncode or not opened():say("class not opened",(row.stdout+row.stderr)[-200:]);sys.exit(3)
        say("class",klass,"open on",origin,"only")
    given=drain("pass",origin,f"--for={minutes}m",f"--reason={reason}","--by=remote-cache-exec")
    token=next((l for l in reversed(given.stdout.splitlines()) if re.fullmatch("[0-9a-f]{32}",l)),None)
    if given.returncode or token is None:say("no pass:",given.stderr[-300:]);sys.exit(3)
    digest=hashlib.sha256(token.encode()).hexdigest()[:32];ends=time.time()+minutes*60
    say("pass given for",origin,"row",f"pass.{origin}.{digest}","| the mark stays");time.sleep(4)
    child=subprocess.Popen(command,env=dict(os.environ,SEMIO_DRAIN_PASS=token),stdout=open(log+".out","w"),stderr=subprocess.STDOUT,start_new_session=True);del token
    while child.poll() is None and job is None and time.time()<ends:
        job=used();others();time.sleep(.5)
    job=job or used()
    if job is None:
        say("the pass let no job in:","it ended" if child.poll() is None else f"the command ended first ({child.returncode})");code=5;sys.exit(code)
    say("job",job,"runs on",origin)
    bad=0;halted=False
    while child.poll() is None:
        time.sleep(5);others()
        try:h=json.load(open(f"/Users/Shared/semio-store/v1/origins/{origin}/host.json"));m=json.load(open(f"/Users/Shared/semio-store/v1/origins/{origin}/memory.json"));bad=bad+1 if h["disk"]["freeBytes"]/2**30<stopbelow or m["level"]!="calm" else 0
        except (OSError,ValueError,KeyError):continue
        if (bad>=3 or own()>=120) and not halted:halted=True;say(f"LIMIT: disk {h['disk']['freeBytes']/2**30:.1f} GiB, level {m['level']}, own requests waiting {own()} s; asking the command to stop and cancelling the job at the scheduler");os.killpg(child.pid,signal.SIGINT);cancel()
    code=child.returncode if child.returncode>=0 else 128-child.returncode;say("command ended",code);say("afterwards:","; ".join(limits()) or "all limits kept");sys.exit(code)
finally:
    if child is not None and child.poll() is None:
        os.killpg(child.pid,signal.SIGINT)
        job=job or used();cancel()
        try:child.wait(60)
        except subprocess.TimeoutExpired:os.killpg(child.pid,signal.SIGKILL)
    if digest is not None and used() is None:drain("clear",f"pass.{origin}.{digest}")
    if opened():drain("clear",origin,f"--only={klass}")

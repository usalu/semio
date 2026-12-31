"""🧪️ One trial job of a held job class on one worker, run on the hub from the checkout root. Closes every other open worker, reads that back, lifts the class, starts the command, puts the class mark back as soon as the job runs on the worker (or after 90 s), opens again exactly what it closed, waits for the command and compares all marks. Ended by a signal it interrupts the command first. When the class stands open on that worker alone (`drain open <worker> --only <class>`), no mark is touched and the command simply runs. A worker under our own "trial pause" is opened together with the class. However it ends, the class mark and the machine marks are as before; a guard of its own session puts them back when this process is killed outright. TRIAL_UNPINNED=1 takes the first job of the class on the worker as its own (a staged offer carries no pin). Usage: python3 -I class-trial.py <typecheck|test-file|cargo> <worker> <log> <seconds> -- <command...>"""
import glob,json,os,re,signal,subprocess,sys,time
os.environ["SEMIO_REPO_SELF_REINSTALL"]="off"
klass,worker,log,limit=sys.argv[1:5];command=sys.argv[6:]
ENTRY="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🏃️entry/🟦️.ts";BUN=sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))[0]
MARKS=".cache/f/sidecars/build-scheduler.drain.json";OPS=".cache/f/sidecars/build-scheduler.operations.json"
out=open(log,"a");say=lambda *w:(print(time.strftime("%H:%M:%S"),*w,flush=True),out.write(" ".join([time.strftime("%Y-%m-%dT%H:%M:%S"),*map(str,w)])+"\n"),out.flush())
rows=lambda:{r["origin"]:r for r in json.load(open(MARKS))["rows"] if r["untilMs"]>time.time()*1000}
def drain(*w):
    r=subprocess.run([BUN,ENTRY,"drain",*w,"--language=en"],capture_output=True,text=True,timeout=60);say("drain",*w[:3],"->",r.returncode,(r.stdout+r.stderr).strip().split("\n")[-1][:140]);return r.returncode==0
iso=lambda ms:time.strftime("%Y-%m-%dT%H:%M:%SZ",time.gmtime(ms/1000))
def back(row):return drain("set","all",f"--only={klass}",f"--reason={row['reason']}",f"--until={iso(row['untilMs'])}",f"--by={row['setBy']}")
GUARD="""import json,os,subprocess,sys,time
pid,marks,key,back=int(sys.argv[1]),sys.argv[2],sys.argv[3],json.loads(sys.argv[4])
def alive():
    try:os.kill(pid,0);return True
    except OSError:return False
while alive():time.sleep(1)
if not any(r["origin"]==key and r["untilMs"]>time.time()*1000 for r in json.load(open(marks))["rows"]):
    for command in back:subprocess.run(command,timeout=60)
"""
def reopen():
    for w in list(closed):
        if (rows().get(w)or{}).get("reason")=="trial window, a few minutes":drain("clear",w)
        else:say(w,"was closed by somebody else meanwhile, stays so")
        closed.remove(w)
def openings():
    for key,row in before.items():
        if key.startswith(f"open.{klass}.") and key not in rows():
            for _ in range(5):
                if drain("open",key.split(".",2)[2],f"--only={klass}",f"--reason={row['reason']}",f"--until={iso(row['untilMs'])}",f"--by={row['setBy']}"):break
                time.sleep(3)
def stop(n,_):raise SystemExit(f"signal {n}")
for n in(signal.SIGTERM,signal.SIGINT,signal.SIGHUP):signal.signal(n,stop)
if f"open.{klass}.{worker}" in rows() and worker not in rows():
    say("the class stands open on",worker,"alone, no window needed");child=subprocess.Popen(command,stdout=open(log+".out","w"),stderr=subprocess.STDOUT,start_new_session=True);start=time.time()
    try:
        try:child.wait(float(limit))
        except subprocess.TimeoutExpired:
            os.killpg(child.pid,signal.SIGINT);say("time is up, asked the command to stop")
            try:child.wait(60)
            except subprocess.TimeoutExpired:os.killpg(child.pid,signal.SIGKILL);child.wait()
    except BaseException:
        os.killpg(child.pid,signal.SIGINT);say("ended from outside, interrupted the command");raise
    say("command ended",child.returncode,"after",round(time.time()-start),"s");say("marks as before");sys.exit(0)
before=rows();mark=before.get("class."+klass);closed=[];others=set();lifted=False;job=None;code=None;child=None
PAUSE="trial pause, at most ten minutes";paused=(before.get(worker)or{}).get("reason")==PAUSE
if mark is None or worker in before and not paused:raise SystemExit(f"nothing to try: class mark {mark is not None}, worker marked {worker in before}")
try:
    seen=json.loads(subprocess.run(["repo","remote-execution","status","--language","en"],capture_output=True,text=True,timeout=90).stdout)["server"]["workers"]
    if worker not in {w["origin"] for w in seen}:raise SystemExit("the worker is not registered")
    for w in seen:
        if w["origin"]!=worker and w["origin"] not in before:
            if not drain("set",w["origin"],"--reason=trial window, a few minutes","--for=20m","--by=remote-cache-exec"):raise SystemExit("could not close "+w["origin"])
            closed.append(w["origin"])
    held=rows();left=[w["origin"] for w in seen if w["origin"]!=worker and w["origin"] not in held]
    if left:raise SystemExit(f"still open: {left}")
    say("all others closed; closed for the window:",closed)
    lifted=True;guard=subprocess.Popen([sys.executable,"-I","-c",GUARD,str(os.getpid()),MARKS,"class."+klass,json.dumps([[BUN,ENTRY,"drain","set","all",f"--only={klass}",f"--reason={mark['reason']}",f"--until={iso(mark['untilMs'])}",f"--by={mark['setBy']}","--language=en"],*[[BUN,ENTRY,"drain","clear",w,"--language=en"] for w in closed],*[[BUN,ENTRY,"drain","open",k.split(".",2)[2],f"--only={klass}",f"--reason={r['reason']}",f"--until={iso(r['untilMs'])}",f"--by={r['setBy']}","--language=en"] for k,r in before.items() if k.startswith(f"open.{klass}.")]])],start_new_session=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    if not drain("clear","all",f"--only={klass}"):raise SystemExit("not lifted")
    if paused and (rows().get(worker)or{}).get("reason")==PAUSE and not drain("clear",worker):raise SystemExit("the pause could not be ended")
    child=subprocess.Popen(command,stdout=open(log+".out","w"),stderr=subprocess.STDOUT,start_new_session=True);start=time.time()
    while child.poll() is None and time.time()<start+float(limit):
        for r in json.load(open(OPS))["operations"]:
            if (r.get("worker")or{}).get("origin")==worker and r["requester"]=="g1-server" and r["id"]!=job and any(p["name"] in("semio-need-class","semio-operation") for p in r["platform"]):
                if not os.environ.get("TRIAL_UNPINNED") and not any(p["name"]=="semio-pin" and p["value"]==worker for p in r["platform"]):
                    if r["id"] not in others:others.add(r["id"]);say("ANOTHER JOB of the class in the window",r["id"],r["requester"])
                    continue
                job=r["id"];say("job",job,"on",worker,"MB",r.get("peakMegabytes"),[p for p in r["platform"] if p["name"] in("semio-need-class","semio-operation","semio-pin")])
        if lifted and (job or time.time()>start+90) and back(mark):lifted=False;reopen()
        time.sleep(1)
    if child.poll() is None:
        os.killpg(child.pid,signal.SIGINT);say("time is up, asked the command to stop")
        try:child.wait(60)
        except subprocess.TimeoutExpired:os.killpg(child.pid,signal.SIGKILL)
    code=child.returncode;say("command ended",code,"after",round(time.time()-start),"s")
finally:
    if child is not None and child.poll() is None:
        os.killpg(child.pid,signal.SIGINT);say("ended from outside, interrupted the command")
        try:child.wait(30)
        except subprocess.TimeoutExpired:os.killpg(child.pid,signal.SIGKILL)
    if lifted:
        for _ in range(5):
            if back(mark):break
            time.sleep(3)
    openings()
    reopen()
    now=rows();key=lambda r:r and(r["reason"],r["setBy"],r["untilMs"]//1000);diff=[k for k in set(before)|set(now) if not(paused and k==worker) and key(before.get(k))!=key(now.get(k))]
    say("marks as before" if not diff else f"MARKS DIFFER: {diff}")

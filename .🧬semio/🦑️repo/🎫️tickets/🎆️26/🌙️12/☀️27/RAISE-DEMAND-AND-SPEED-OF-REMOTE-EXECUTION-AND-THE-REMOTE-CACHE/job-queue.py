"""🧾️ Runs carried jobs one after another on one open machine: reads the queue file anew before each, starts the first job without a result through one-watched-job.py, ends it when a unit waits twice for growth, and writes time, exit, counters and the red lines. A job with `needs` runs only when that one was green, one with `unless` only when none of those ended at a limit, waited for growth or did not run. A job the scheduler declines because lent units hold the memory is sent again, 30 times at most. On a marked or lent machine the source is sent first by a call the mark refuses, then each try gets a one-job pass (with-pass.py), the mark stays for everybody else. Ends after <idle minutes> without a new job. Usage, from the checkout root on the hub: python3 -I job-queue.py <machine> <queue.jsonl> <idle minutes>
A line: {"id","memory","first","last","seconds","needs"?,"words":[words after `cargo carried`]}"""
import collections,json,os,re,signal,subprocess,sys,time
W,Q,idle=sys.argv[1],sys.argv[2],float(sys.argv[3])*60;H=os.path.dirname(os.path.abspath(__file__))+"/";F=os.path.dirname(Q)+"/";BUN=os.path.expanduser("~/.local/bin/bun");R=Q.replace(".jsonl",".results.jsonl")
env={**os.environ,"SEMIO_FLEET_RUN_FALLBACK":"off","SEMIO_REPO_SELF_REINSTALL":"off"};iso=lambda t:time.strftime("%Y-%m-%dT%H:%M:%SZ",time.gmtime(t));last=time.time();tries=collections.Counter()
rows=lambda p:[json.loads(l) for l in open(p,encoding="utf8") if l.strip()] if os.path.exists(p) else []
def note(r):
    open(R,"a",encoding="utf8").write(json.dumps(r,ensure_ascii=False)+"\n");print(time.strftime("%T"),json.dumps(r,ensure_ascii=False)[:900],flush=True)
while time.time()-last<idle:
    done={r["id"]:r for r in rows(R)};job=next((j for j in rows(Q) if j["id"] not in done),None)
    if job is None:time.sleep(5);continue
    halted=next((i for i in job.get("unless",[]) if i not in done or done[i].get("stalled") or done[i].get("limited") or done[i].get("exit") is None),None)
    if halted:note({"id":job["id"],"exit":None,"why":f"{halted} ended at a limit or did not run"});last=time.time();continue
    if job.get("needs") and done.get(job["needs"],{}).get("exit")!=0:note({"id":job["id"],"exit":None,"why":f"{job['needs']} was not green"});last=time.time();continue
    base=F+f"queue-{W}-{job['id']}";words=list(job["words"]);marked=any(r["origin"]==W and r["untilMs"]>time.time()*1000 for r in json.load(open(".cache/f/sidecars/build-scheduler.drain.json"))["rows"])
    call=lambda:["repo","--language=en","fleet","run","--on",W,f"--memory={job['memory']}",f"--seconds={job['seconds']}","cargo","carried",*words];stalled=None
    at=next(i for i,w in enumerate(words) if w.startswith("--source="))
    if marked and os.path.isdir(words[at][9:]):
        print(time.strftime("%T"),job["id"],"sending the source",flush=True);t=subprocess.run(call(),capture_output=True,text=True,env=env);t=t.stdout+t.stderr;sent=re.findall(r"name it again with --source=([0-9a-f]{64})",t)
        if not sent:note({"id":job["id"],"exit":None,"why":"the source could not be sent: "+t[-600:]});last=time.time();continue
        words[at]="--source="+sent[-1];print(time.strftime("%T"),job["id"],"source is there",sent[-1],flush=True)
    out=open(base+".out","w");base_out=base+".out"
    watched=[sys.executable,"-I",H+"one-watched-job.py",W,str(job["memory"]),str(job["first"]),str(job["last"]),"60" if not marked else "8",base+".log",*(["--passed"] if marked else []),"--",*call()]
    if marked:watched=[sys.executable,"-I",H+"with-pass.py",W,"10","carried job "+job["id"],"--",*watched]
    p=subprocess.Popen(watched,stdout=out,stderr=subprocess.STDOUT,env=env,start_new_session=True)
    text=lambda:open(base_out,errors="replace").read() if os.path.exists(base_out) else ""
    while p.poll() is None:
        time.sleep(3);t=text()
        c=collections.Counter(re.findall(r"\[admission\] unit (\S+) still waits for \d+ MB of grant growth",t))
        if stalled is None and c and max(c.values())>=2:stalled=re.findall(r"\[admission\] (unit .*?reserved)",t)[-1];os.killpg(p.pid,signal.SIGTERM)
    if not os.path.exists(base+".log") and "no pass" in text() and tries[job["id"]]<30:
        tries[job["id"]]+=1;print(time.strftime("%T"),job["id"],"got no pass; try",tries[job["id"]],flush=True);last=time.time();time.sleep(30);continue
    t=text();log=open(base+".log").read() if os.path.exists(base+".log") else "";began=re.search(r"^(\S+) job ",log,re.M);end=re.findall(r"^(\S+) (?:command )?ended (.*)$",log,re.M);span=None
    if began and end:
        a,b=(time.mktime(time.strptime(x,"%Y-%m-%dT%H:%M:%S")) for x in(began[1],end[-1][0]));time.sleep(12)
        span=subprocess.run([BUN,H+"units-in-window.ts",W,iso(a),iso(b+5)],capture_output=True,text=True).stdout.strip()
        span={"from":began[1],"to":end[-1][0],"seconds":round(b-a),"units":span[span.find("{"):]}
    if p.returncode==2 and not began and "refused after accepting, by not-ready" in t and tries[job["id"]]<30:
        tries[job["id"]]+=1;print(time.strftime("%T"),job["id"],"the machine was not ready; try",tries[job["id"]],flush=True);last=time.time();time.sleep(60);continue
    if (p.returncode==2 and re.search(r"no worker could take the operation: .*by memory",t) or p.returncode==3 and "not started within" in t) and tries[job["id"]]<30:
        tries[job["id"]]+=1;print(time.strftime("%T"),job["id"],"declined for memory, lent units hold it; try",tries[job["id"]],flush=True);last=time.time();time.sleep(10);continue
    red=collections.Counter(re.findall(r"^(?:error(?:\[E\d+\])?: .{0,200}|test \S+ \.\.\. FAILED|.*panicked at .{0,160})",t,re.M)).most_common(12)
    note({"id":job["id"],"exit":p.returncode,"stalled":stalled,"limited":(re.findall(r"LIMIT: (.*)",log) or [None])[-1],"lanes":sorted(set(re.findall(r"building in lane (\S+)",t))),"diskBefore":(re.findall(r"started, disk ([0-9.]+)",log) or [None])[-1],**(span or {}),"machine":end[-1][1] if end else log.strip().split("\n")[-1][:200],"cargo":re.findall(r"Finished .*? in .*|test result: .*|finished on .*? in .*",t)[-6:],"red":red});last=time.time()

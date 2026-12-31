"""🧪️ Runs test files of a stage on g1-m16 instead of the hub's slot, one after the other. First it asks the list of banned tests (check-banned.py) and sends nothing when one is on it or cannot be read. For each file it stands in the one line of the machine (`m16_line.py`: who has room goes first, the smallest before the larger; a file without room stays in the line), closes the other open workers for the few seconds until the job is placed, opens the class of test files, and puts every mark back (class-trial.py). Nothing runs on the hub when g1-m16 takes nothing. Run it on the hub from the checkout root:
python3 -I "<this file>" [--on g1-m21] <stage folder> <test file...>
--on names another machine than g1-m16. It is taken only while the class of test files stands open on that very machine and the machine itself is not closed: this script lifts no hold for it. Its line waits for 512 MB, or for what the file budgets name; whether the job fits is decided by the machine itself, and a job refused for memory goes back into the line. Every attempt is written to ~/.local/share/semio/test-on-machines.tsv (time, machine asked, lines that say a machine is behind, stage, file). With several machines open the scheduler may place a file on any of them; the last line names those that ran.
M16_FIRST=1 puts the files in front of all waiting ones, only on the word of the main session.
Exit 0: all passed. 1: a test failed. 2: g1-m16 took at least one file not at all (14 hours without room, or no answer): run that one in the hub's slot. 3: nothing was sent (a banned test, a stage that changed meanwhile).
A pass counts as the official run of a stage of pure TypeScript when the last line says so and every test file of the stage has run here or in the slot; tests that need a compiler, images, services of the hub or more than 2 GB stay with the slot; a failure here is repeated once in the slot before anybody repairs (word of the main session, 30 December 2026)."""
import fcntl,glob,hashlib,json,os,re,subprocess,sys,tempfile,time
W="g1-m16"
if sys.argv[1:2]==["--on"]:W=(sys.argv[2:3] or [""])[0];del sys.argv[1:3]
if len(sys.argv)<3 or not re.fullmatch(r"g1-m\d\d",W):sys.exit(__doc__)
os.environ["TEST_ON_MACHINE"]=W;ran=set();behind=[]
HERE=os.path.dirname(os.path.abspath(__file__))+"/";B=f"/Users/Shared/semio-store/v1/origins/{W}/";MARKS=".cache/f/sidecars/build-scheduler.drain.json";HOME=os.path.expanduser("~/");LOGS=HOME+".local/share/semio/rce-logs/on-m16/"
if not os.path.exists(MARKS):sys.exit("start it on the hub, from the checkout root")
os.makedirs(LOGS,exist_ok=True);os.environ.update(SEMIO_REPO_SELF_REINSTALL="off",BUN_RUNTIME_TRANSPILER_CACHE_PATH="0",TRIAL_UNPINNED="1")
say=lambda *w:print(time.strftime("%H:%M:%S"),*w,flush=True)
def fingerprint(stage):
    h=hashlib.sha256();rows=json.load(open(stage+"/stage.json"))
    for p in sorted(rows["bases"]):
        try:h.update(p.encode()+b"\0"+hashlib.sha256(open(stage+"/tree/"+p,"rb").read()).digest())
        except FileNotFoundError:h.update(p.encode()+b"\0deleted")
    return h.hexdigest()[:16]
def banned(paths):
    with tempfile.NamedTemporaryFile("w",suffix=".txt",encoding="utf8") as f:
        f.write("".join(f"repo stage test x -- '{p}'\n" for p in paths));f.flush()
        r=subprocess.run(["python3","-I",HERE+"../FAST-LANDINGS-AND-TESTS/check-banned.py",f.name],capture_output=True,text=True)
    return None if r.returncode==0 else (r.stdout+r.stderr).strip()[-900:] or f"exit {r.returncode}"
sys.path.insert(0,HERE);from m16_line import Line
def opened():
    now={r["origin"] for r in json.load(open(MARKS))["rows"] if r["untilMs"]>time.time()*1000};return W=="g1-m16" or ("open.test-file."+W in now and W not in now)
def turn(stage,path):
    r=subprocess.run([HOME+".local/bin/bun",HERE+"need-of.ts",path],capture_output=True,text=True);row=int(r.stdout.strip() or 0) if r.returncode==0 else 0;need=max(1536,row)+200 if W=="g1-m16" else max(512,row)
    for _ in range(12):
        try:
            with Line(need,say):
                if not opened():say(W,"is not open for test files, nothing sent");return 2
                code=once(stage,path)
        except TimeoutError as error:say(W,"had no room in 14 hours,",error);return 2
        if code is not None:return code
        time.sleep(60)
    return 2
def once(stage,path):
    log=LOGS+time.strftime("%m%d-%H%M%S-")+re.sub(r"[^A-Za-z0-9-]+","",os.path.basename(stage.rstrip("/")))[:60]+".log";say("goes to",W+":",path[-90:]);say("log",log+".out")
    child=subprocess.Popen(["python3","-I",HERE+"class-trial.py","test-file",W,log,"900","--",HOME+".local/bin/bun",HERE+"offer-staged-test.ts",stage,path],stdout=subprocess.DEVNULL)
    try:child.wait()
    except BaseException:child.terminate();child.wait();raise
    text=open(log+".out",errors="replace").read() if os.path.exists(log+".out") else ""
    if "marks as before" not in open(log).read():say("ATTENTION: a mark may differ, tell remote-cache-exec:",log)
    late=[l.strip()[:300] for l in text.split("\n") if re.search(r"replica-behind|replica is behind|does not hold the revision of the requester",l)];behind.extend(late)
    with open(HOME+".local/share/semio/test-on-machines.tsv","a") as f:f.write("\t".join([time.strftime("%F %T"),W,str(len(late)),os.path.basename(stage),path[-90:]])+"\n")
    answer=re.search(r'^\{\n "kind".*?^\}',text,re.S|re.M);answer=json.loads(answer.group(0)) if answer else {}
    if answer.get("kind")!="verdict":
        momentary=answer.get("reason") in("queue-timeout","no-idle-machine","capacity","headroom","infrastructure");say("not taken:",answer.get("reason") or text.strip()[-400:] or "no answer","- back into the line" if momentary else "");return None if momentary else 2
    say("PASSED" if answer["passed"] else "FAILED",answer["counts"],answer["seconds"],"s on",answer["worker"]);ran.add(str(answer["worker"]))
    for line in [*answer.get("failures",[]),*answer.get("lines",[])][:40]:print("  ",line if isinstance(line,str) else json.dumps(line,ensure_ascii=False)[:600])
    return 0 if answer["passed"] else 1
stage=os.path.abspath(os.path.expanduser(sys.argv[1]));paths=sys.argv[2:];reason=banned(paths)
if not opened():say(W,"is not open for test files, nothing sent");sys.exit(2)
if reason:say("NOTHING SENT: a test is banned on workers, or the list could not be read");print(reason);sys.exit(3)
reach=subprocess.run(["python3","-I",glob.glob(HERE+"../../☀️17/SATURATE*/stage-reach.py")[0],os.path.basename(stage)],capture_output=True,text=True).stdout.strip().split("\n")[0]
clean=reach.startswith("clean ");mark=fingerprint(stage);say("stage",os.path.basename(stage),"text",mark,"| reach:",reach[:200]);codes=[]
for path in paths:
    if fingerprint(stage)!=mark:say("NOTHING MORE SENT: the stage changed since the start");codes.append(3);break
    codes.append(turn(stage,path))
where=", ".join(sorted(ran)) or "none";same=fingerprint(stage)==mark;code=1 if 1 in codes else 3 if 3 in codes else 2 if 2 in codes else 0
say("lines that say a machine is behind:",len(behind),*sorted(set(behind))[:3]);say(f"HAND-OVER exit {code} | worker {where} | {codes.count(0)} of {len(paths)} files passed | text {mark}{'' if same else ' CHANGED DURING THE RUN'} | reach {'clean' if clean else 'NOT CLEAN'} |","counts as the official run of these files" if code==0 and clean and same else "does NOT count as an official run")
sys.exit(code)

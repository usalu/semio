"""🤲️ Lends one marked worker open for compile units and watches it, on the hub, without any session. The machine's own mark stays in place the whole time: every 60 seconds the lend is renewed for 4 minutes (`drain lend`), so when this program ends in ANY way (also with the app or the hub) the mark holds again by itself within 4 minutes. When a limit breaks, at the agreed end and on a signal the mark is set anew with the cause, which ends the lend at once. Tests, type checks and remote operations never enter a lent machine. Ends for good at: disk below <GiB>, danger of the memory guard for 60 s, a sync round above <seconds>, a new sync process, records older than five minutes, a mark somebody else set or took away, or a renewal that failed three times. Does not start unless the hub's scheduler runs the code of its disk and that code knows a lend.
Usage, from the checkout root on the hub: python3 -I lend-for-units.py <worker> <hours> <disk GiB> <round seconds> <log> [still]
With `still` the machine's own log of sent changes (`head.json`) is noted at the start too and compared every minute: a machine that holds unsent work and has sent nothing since its sync started must stay so, else the lend ends.
LEND_TEST=<folder> replaces the command, the records and the times for a try without the hub's scheduler."""
import json,os,signal,subprocess,sys,time
W,hours,floor,longest,log=sys.argv[1],float(sys.argv[2]),float(sys.argv[3]),float(sys.argv[4]),sys.argv[5]
os.environ.update(SEMIO_REPO_SELF_REINSTALL="off",BUN_RUNTIME_TRANSPILER_CACHE_PATH="0")
RE="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/";T=os.environ.get("LEND_TEST")
STORE=T or "/Users/Shared/semio-store/v1/origins";SIDE=T or ".cache/f/sidecars";MARKS=SIDE+"/build-scheduler.drain.json";OPS=SIDE+"/build-scheduler.operations.json";B=f"{STORE}/{W}/"
DRAIN=[sys.executable,"-I",T+"/drain.py"] if T else [os.path.expanduser("~/.local/bin/bun"),RE+"🏃️entry/🟦️.ts","drain"];RENEW,STEP,DANGER=(3,.2,2) if T else (60,2,60)
def say(*w):
    line=time.strftime("%Y-%m-%dT%H:%M:%S ")+" ".join(map(str,w));print(line,flush=True);open(log,"a").write(line+"\n")
rows=lambda:{r["origin"]:r for r in json.load(open(MARKS))["rows"] if r["untilMs"]>time.time()*1000}
def run(words):
    try:r=subprocess.run([*DRAIN,*words,"--by=remote-cache-exec","--language=en"],capture_output=True,text=True,timeout=45)
    except subprocess.TimeoutExpired:say("the drain command gave no answer in 45 s");return False
    if r.returncode:say(r.returncode,(r.stdout+r.stderr).strip().split("\n")[-1][:220])
    return r.returncode==0
def leave(n,_):raise SystemExit(f"signal {n}")
for n in(signal.SIGTERM,signal.SIGINT,signal.SIGHUP):signal.signal(n,leave)
load=lambda n:json.load(open(B+n));look=lambda:(load("activity.json"),load("memory.json"))
if not T:
    role=json.load(open(STORE+"/g1-server/sidecar-code.json"))["roles"]["scheduler"]
    if role["startedMs"]<1798727410000 or "schedulerLentUntilV1" not in open(RE+"🗓️scheduler/🟦️.ts",encoding="utf8").read():raise SystemExit("not opened: the hub's scheduler does not run code that knows a lend")
first=rows().get(W);a,m=look();start=a["startedMs"];disk=m["host"]["swapVolumeFreeMegabytes"]/1024
if first is None or disk<floor+3:raise SystemExit(f"not opened: marked {first is not None}, disk {disk:.1f}")
say("before:",W,"disk",round(disk,1),"round s",round(a["turnMs"]/1000),"mark stays:",first["reason"])
still="still" in sys.argv[6:];sent=lambda:tuple(load("head.json")[k] for k in("segment","events","hlc"));quiet=sent() if still else None;compared=time.time()
if still:
    say("noted: sync started",start,"sent log",quiet)
    if int(quiet[2].split("-")[0])>=start:raise SystemExit("not opened: it has sent changes since its sync started")
stamp=first["setAtMs"];why="its watcher ended";seen=set();rounds=[];danger=last=None;units=0;others={};bad=missed=0;told=renewed=0;end=time.time()+hours*3600
try:
    while time.time()<end:
        if time.time()-renewed>=RENEW:
            if run(["lend",W,"--for=4m"]):missed=0;renewed=time.time()
            else:
                missed+=1;renewed=time.time()-RENEW+5*(RENEW/60)
                if missed>=3:why="the lend could not be renewed";raise SystemExit(why)
        time.sleep(STEP);held=rows().get(W)
        if held is None or held["setAtMs"]!=stamp:why=None;say("the mark was changed by somebody else, the watch ends:",held and held["reason"]);break
        try:ops=json.load(open(OPS))["operations"]
        except (OSError,ValueError):ops=[]
        for r in ops:
            k=(r["id"],r.get("attempt"))
            if (r.get("worker")or{}).get("origin")!=W or k in seen:continue
            seen.add(k);p={x["name"]:x["value"] for x in r["platform"]};kind=p.get("semio-operation")or p.get("semio-need-class");say("job",r["id"][:8],"from",r.get("requester"),"MB",r.get("peakMegabytes"),kind or "")
            if kind is None:units+=1
            else:others[kind]=others.get(kind,0)+1;say("OTHER JOB, a lend must not let it in:",kind)
        try:a,m=look();bad=0
        except (OSError,ValueError):
            bad+=1
            if bad>=150:why="its records are unreadable";raise SystemExit(why)
            continue
        disk=m["host"]["swapVolumeFreeMegabytes"]/1024;danger=(danger or time.time()) if m["level"]=="danger" else None
        if a["turnMs"]!=last:last=a["turnMs"];rounds.append(last/1000)
        if disk<floor:why=f"disk {disk:.1f} GiB";raise SystemExit(why)
        if danger and time.time()-danger>=DANGER:why="memory danger for 60 s";raise SystemExit(why)
        if last/1000>longest:why=f"sync round {last/1000:.0f} s";raise SystemExit(why)
        if a["startedMs"]!=start:why="its sync started anew";raise SystemExit(why)
        if still and time.time()-compared>=min(60,RENEW):
            try:now=sent();compared=time.time()
            except (OSError,ValueError,KeyError):now=quiet if time.time()-compared<180 else None
            if now!=quiet:why=f"it sends changes of its own: {quiet} is now {now}";raise SystemExit(why)
        if time.time()*1000-min(a["wallMs"],m["atMs"])>3e5:why="its records are older than five minutes";raise SystemExit(why)
        if time.time()-told>300:told=time.time();say("units",units,"others",others,"disk",round(disk,1),"available",m["host"]["availableMegabytes"],"swap",m["host"]["swapUsedMegabytes"],m["level"],"left",a["total"]-a["done"],"rounds s",[round(x) for x in rounds[-12:]])
    else:why="the agreed end"
finally:
    for n in(signal.SIGTERM,signal.SIGINT,signal.SIGHUP):signal.signal(n,signal.SIG_IGN)
    if why is not None:
        say("CLOSING:",why)
        for _ in range(20):
            if run(["set",W,"--reason="+f"closed by its watcher: {why}; opened only on the word of the main session"[:200],"--for=72h"]):break
            time.sleep(3)
        else:say("ATTENTION: the mark was not set anew; the lend ends by itself within 4 minutes")

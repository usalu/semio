"""🚪️ Opens one machine for compile units by a lend, when everything it needs is there, and says exactly what is missing when not. Read only with --look. In order it asks: the sandbox, priority and lend stages are live; the hub's scheduler and the machine's agent run that code; the green priority proof of THIS machine came after its agent started; disk, memory, swap, sync round, backlog, records and readiness are within the limits of the table. Then it starts lend-for-units.py and close-early-2.py. One machine per call, each on the word of the main session.
Usage, from the checkout root on the hub: python3 -I open-next.py --look [<worker>...] | open-next.py <worker>"""
import hashlib,json,os,re,subprocess,sys,time
H=os.path.dirname(os.path.abspath(__file__))+"/";B="/Users/Shared/semio-store/v1/origins/";R=os.environ.get("RCE_LOGS") or os.path.expanduser(time.strftime("~/.local/share/semio/rce-logs/%Y%m%d"));S=os.path.expanduser("~/.local/share/semio/")
#        disk floor GiB, two rounds s, swap MB, own requests waiting s
TABLE={"g1-m10":(26,90,3000,60),"g1-m18":(12,200,6000,60),"g1-m07":(18,90,3000,60),"g1-m16":(15,90,6000,60),"g1-m14":(26,90,3000,60),"g1-m22":(26,90,3000,60),"g1-m17":(26,90,3000,60),"g1-m21":(30,90,4000,60)}
STILL={"g1-m17","g1-m22"};FRESH={"g1-m17","g1-m22"}
RE="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/"
def load(w,n):
    try:return json.load(open(B+w+"/"+n,encoding="utf8"))
    except (OSError,ValueError):return {}
has=lambda p,word:word in open(RE+p,encoding="utf8").read()
def common():
    s=load("g1-server","sidecar-code.json").get("roles",{}).get("scheduler",{});out=[]
    if not has("👷️worker/🟦️.ts","awaitRemoteExecutionSandboxV1"):out.append("the sandbox stage is not live")
    if not has("👷️worker/🟦️.ts","lowerLentWorkV1"):out.append("the priority stage is not live")
    if not has("🗓️scheduler/🟦️.ts","schedulerLentUntilV1"):out.append("the lend stage is not live")
    if (s.get("startedMs") or 0)<1798727410000:out.append("the hub's scheduler started before the lend was live")
    return out
PRIORITY="🧰️framework/🔨️modules/🏃️process/🪜️priority/"
def way():
    """🪜️ The sum of all that lowers lent work: the priority module without its tests and the places in the worker that use it."""
    d=hashlib.sha256();files=sorted(os.path.join(a,f) for a,_,fs in os.walk(PRIORITY) for f in fs if "🧪" not in a+f and not f.startswith("."));w=open(RE+"👷️worker/🟦️.ts",encoding="utf8").read()
    for f in files:d.update(f.encode()+b"\0"+open(f,"rb").read()+b"\0")
    uses=[l for l in w.split("\n") if "realBuildPriorityPortsV1" in l]+re.findall(r"\(run\.lower\?\?lowerLentWorkV1\)\(pid\)",w)
    if len(files)<1 or len(uses)<4:raise SystemExit("the places that lower lent work are not where they were; look before opening")
    d.update("\n".join(uses).encode());return d.hexdigest()
def since():
    """⏱️ Since when, in ms, the hub's text lowers lent work as it does now; a new sum begins at the moment it is first seen."""
    p=H+"priority-way.json";known=json.load(open(p)) if os.path.exists(p) else [];now=way()
    if not known or known[-1]["sum"]!=now:
        known.append({"sum":now,"sinceMs":round(time.time()*1000)});open(p+".new","w").write(json.dumps(known,indent=1));os.rename(p+".new",p)
    return known[-1]["sinceMs"]
def proof(w,started):
    """🧾️ Whether a green proof of this machine counts: taken since its agent started, or 15 minutes or more after the way of lowering last changed, so that a restart for other code needs no new one."""
    started=started if w in FRESH and started<1798736400000 else min(started,since()+900000) if started>since() else started
    for day in sorted(filter(str.isdigit,os.listdir(S+"rce-logs")),reverse=True)[:3]:
        p=f"{S}rce-logs/{day}/nice-proof-{w}.log"
        if os.path.isfile(p):
            ends=re.findall(r"^(\S+) command ended (\d+)$",open(p).read(),re.M)
            if ends and ends[-1][1]=="0" and time.mktime(time.strptime(ends[-1][0],"%Y-%m-%dT%H:%M:%S"))*1000>started:return True
    return False
def missing(w):
    floor,rounds,swap,_=TABLE[w];m,a,t,c=load(w,"memory.json"),load(w,"activity.json"),load(w,"attest.json"),load(w,"sidecar-code.json").get("roles",{}).get("agent",{});out=[]
    if not m or time.time()*1000-m["atMs"]>180000:return ["its records are older than three minutes"]
    h=m["host"];hub=load("g1-server","sidecar-code.json")["roles"]["agent"]["disk"];marks={r["origin"] for r in json.load(open(".cache/f/sidecars/build-scheduler.drain.json"))["rows"] if r["untilMs"]>time.time()*1000};disk=h["swapVolumeFreeMegabytes"]/1024
    if w not in marks:out.append("it carries no mark, there is nothing to lend")
    if (c.get("startedMs") or 0)<1798733312000:out.append("its agent is older than the block of 17:08:32")
    elif not proof(w,c.get("startedMs") or 0):out.append("no green priority proof for the way lent work is lowered now")
    if load(w,"promoted.json").get("behindSinceMs") and time.time()*1000-load(w,"promoted.json")["behindSinceMs"]>1800000:out.append("it cannot seal its tools")
    if load(w,"ready.json").get("state")!="ready":out.append("not ready")
    if disk<floor+3:out.append(f"disk {disk:.1f} GiB, needs {floor+3}")
    if h["swapUsedMegabytes"]>=swap:out.append(f"swap {h['swapUsedMegabytes']} MB, limit {swap}")
    if m["level"]!="calm":out.append("memory "+m["level"])
    if (a.get("turnMs") or 0)/1000>=rounds:out.append(f"sync round {a['turnMs']/1000:.0f} s")
    if ((t.get("queue") or {}).get("incoming") or 0)>=300:out.append("backlog")
    if load(w,"waiters.json").get("count",0):out.append("somebody waits there")
    return out
if __name__=="__main__":
    args=sys.argv[1:];every=common()
    if args[:1]==["--look"]:
        print("for all:","; ".join(every) or "everything is there")
        for w in args[1:] or TABLE:print(w,"|","; ".join(missing(w)) or "nothing missing")
        sys.exit(0)
    w=args[0];why=every+missing(w)
    if why:sys.exit(f"{w} not opened: "+"; ".join(why))
    floor,rounds,swap,waits=TABLE[w];log,err=f"{R}/open-{w[3:]}.log",f"{R}/open-{w[3:]}.err";os.makedirs(R,exist_ok=True)
    if subprocess.run(["pgrep","-f",f"lend-for-units.py {w} "],capture_output=True).returncode==0:sys.exit("a watcher runs already")
    apart=lambda *words:subprocess.run([sys.executable,"-I",H+"start-apart.py",err,sys.executable,"-I",*words],capture_output=True,text=True)
    first=apart(H+"lend-for-units.py",w,"24",str(floor),"240",log,*(["still"] if w in STILL else []))
    if first.returncode:sys.exit("the watcher did not start: "+first.stderr[-300:])
    pid=first.stdout.strip();second=apart(H+"close-early-2.py",w,pid,log,f"rounds={rounds}",f"swap={swap}","attest=300",f"waiting={waits}","backlog=1000","sandbox=full")
    if second.returncode:
        os.kill(int(pid),15);sys.exit("the second watcher did not start, the first one was ended: "+second.stderr[-300:])
    print("opened",w,"watchers",pid,second.stdout.strip())

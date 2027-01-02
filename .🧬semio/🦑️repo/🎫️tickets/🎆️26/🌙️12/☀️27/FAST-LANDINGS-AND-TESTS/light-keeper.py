#!/usr/bin/env python3
"""🪫️ light-keeper.py: the light line belongs to this program and no more to a chat. A run is a file in `~/.local/share/semio/light-turns/jobs`. One keeper, detached from every chat, puts the waiting runs together so that several share one copy, and starts each such SHARED TURN in a session of its own; neither the end of a chat nor of the keeper ends it.
How a turn is put together (coordinating session, 31 December, 05:58): the first waiting run by `light-turns/order`, then every further one, in order, that shares no file of its stage with those already in (or belongs to the same stage), up to MOST test files. Green sides first; red and live sides (their result is wanted as it falls) together afterwards. A run with a file that took LONG seconds last time comes at the end, and never on more than all turns but one. Alone goes: a stage whose reach is not clean (a stricter lock would hold for all), one that does not fit live, and a run that was red or gave no result in a shared turn. So a green file counts, tested together with the others; a red one is repeated alone before it counts. The same stage with the same sum and test files is never taken twice; `--again` asks for it on purpose.
Memory of a group: the highest peak its files are known to have had, plus a quarter, at least 768 MB; what `--memory` asked is the least that is booked; a file once ended for its memory counts with that figure and a fifth more.
Usage: add <stage> [--memory MB] [--again] [--alone] (<test file>... | --list <file>) | drop <stage or part of an id> (one that waits) | first <part of an id> (before all others; only for what a landing waits for) | apart <log> <command>... (any other command, just as detached; its last line is EXIT <number>) | status (only tells, starts nothing) | rate | keep (starts the keeper when none runs) | --test
While the line is paused (`quiet`), only the stages named in `light-turns/quiet-pass` go, one run at a time, in the order of that file; they stand there by the word of the coordinating session, so the load of the hub is not asked for them."""
import fcntl,glob,hashlib,json,os,re,shutil,signal,subprocess,sys,tempfile,time
from concurrent.futures import ThreadPoolExecutor
H=os.path.dirname(os.path.abspath(__file__));S=os.environ.get("KEEPER_STAGES") or os.path.expanduser("~/.local/share/semio/");D=os.environ.get("LIGHT_TURNS") or S+"light-turns";J=D+"/jobs/";B=D+"/shared/";LIVE=os.environ.get("KEEPER_LIVE") or os.path.expanduser("~/Documents/semio");AHEAD=int(os.environ.get("KEEPER_AHEAD") or 2);SIDE=int(os.environ.get("KEEPER_SIDE") or 2);MOST=15;LONG=300;GROUP=5
RUN=os.environ.get("KEEPER_RUN") or H+"/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/parallel-stage-test.sh";REACH=os.environ.get("KEEPER_REACH") or H+"/../../☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/stage-reach.py"
def write(p,d):
    with open(p+f".{os.getpid()}","w",encoding="utf8") as f:json.dump(d,f,ensure_ascii=False,indent=1)
    os.replace(p+f".{os.getpid()}",p)
def read(p):
    try:return json.load(open(p,encoding="utf8"))
    except (OSError,ValueError):return None
def every(folder):return [x for n in sorted(os.listdir(folder)) if n.endswith(".json") for x in [read(folder+n)] if x]
jobs=lambda:every(J)
def sha(p):
    try:return hashlib.sha256(open(p,"rb").read()).hexdigest()
    except OSError:return None
def total(stage):
    t=hashlib.sha256();b=S+stage+"/tree/"
    for p in sorted(os.path.join(a,f) for a,_,fs in os.walk(b) for f in fs if not f.startswith("._")):t.update((p[len(b):]+"\0"+sha(p)+"\n").encode())
    return t.hexdigest()[:16]
BORN=[0.0,{}]
def born(pid,fresh=False):
    """🐣️ When a process began, from one look at all processes that counts for two seconds: a question per turn started some thirty processes a second on the hub (31 December, 22:41)."""
    if fresh or time.time()-BORN[0]>2 or time.time()<BORN[0]:BORN[:]=[time.time(),{int(l.split(None,1)[0]):l.split(None,1)[1].strip() for l in subprocess.run(["ps","-axo","pid=,lstart="],capture_output=True,text=True).stdout.split("\n") if len(l.split(None,1))==2}]
    return BORN[1].get(int(pid),"")
def lives(x):
    """💓️ Whether the program of a run or a turn still lives: its number and its start time, so a number used again does not count."""
    return bool(x and x.get("pid") and x.get("born")) and born(x["pid"])==x["born"]
def body(p):
    try:return open(p,encoding="utf8",errors="replace").read()
    except OSError:return ""
REACHED={}
result=lambda j:read(J+j["id"]+".result")
def state(j):
    if os.path.exists(J+j["id"]+".result"):return "ended"
    if lives(j) or j.get("turn") and lives(read(B+j["turn"]+".json")):return "runs"
    return "cut off" if j.get("tries",0)>=4 else "waits"
def order():
    try:return [n for n in (l.split("#")[0].strip() for l in open(D+"/order",encoding="utf8")) if n]
    except OSError:return []
def begun(text):
    """🎬️ Whether a turn has really begun: its log holds more than the words of the line that it is waiting (on 1 January 2027 two turns "ran" for twenty minutes that only waited)."""
    return any(l.strip() and not l.startswith(("[light] nothing starts now","[light] waiting for a turn","[light] another run of this stage")) for l in text.split("\n"))
def place(j,names):return (next((i for i,n in enumerate(names) if j["stage"].startswith(n)),len(names)),len(j["tests"]),j["added"])
plain=lambda j:bool(re.search(r"-red-|-RED-|-live-|-live-side",j["stage"])) and not j["stage"].startswith("landed-")
def known():
    """📒️ What each test file took and used at most in its runs so far, by the short sum of its path, from the result folders of the runs; a peak belongs to the whole group, so the lowest one seen counts. A file cut off by the limit of 20 minutes counts with 1,200 seconds."""
    k=read(D+"/known.json") or {};k=k if k.get("version")==2 else {"seen":[],"files":{}};k["version"]=2;seen=set(k["seen"]);files=k["files"]
    for d in glob.glob((os.environ.get("TMPDIR") or tempfile.gettempdir()).rstrip("/")+"/parallel.*"):
        n=os.path.basename(d);ends=glob.glob(d+"/*.exit")
        if n in seen or not ends or time.time()-max(map(os.path.getmtime,ends))<120:continue
        seen.add(n);peaks=[int(x) for b in glob.glob(d+"/booking.*") for x in re.findall(r"^\[bounded\] exit -?\d+, peak (\d+) MB",body(b),re.M)]
        if any("ENDED: over" in body(b) for b in glob.glob(d+"/booking.*")):
            for l in glob.glob(d+"/*.log"):
                if not os.path.exists(l[:-4]+".exit"):files.setdefault(os.path.basename(l)[:-4],{}).update(at=os.path.getmtime(l),seconds=1200)
        over=[int(x) for b in glob.glob(d+"/booking.*") for x in re.findall(r"^\[bounded\] ENDED: (\d+) MB in use",body(b),re.M)]
        if over:
            for l in glob.glob(d+"/*.log"):
                if not os.path.exists(l[:-4]+".exit"):f=files.setdefault(os.path.basename(l)[:-4],{"at":0});f["over"]=max(f.get("over",0),max(over))
        for e in ends:
            h=os.path.basename(e)[:-5];m=re.findall(r"\[([\d.]+)(ms|s)\]\s*$",body(e[:-5]+".log").strip()[-200:]);f=files.setdefault(h,{"at":0})
            if m and os.path.getmtime(e)>f.get("at",0):f.update(at=os.path.getmtime(e),seconds=float(m[-1][0])/(1000 if m[-1][1]=="ms" else 1))
            if peaks:f["peak"]=min(f.get("peak",1<<30),max(peaks))
    k["seen"]=sorted(seen);write(D+"/known.json",k);return files
short=lambda t:hashlib.sha1(t.encode()).hexdigest()[:12]
def longest(j,files):return max((files.get(short(t),{}).get("seconds",0) for t in j["tests"]),default=0)
def memory(tests,files,asked=0):return max([768,asked]+[int(max(f.get("peak",0),f.get("over",0)*1.2)*1.25) for t in tests for f in [files.get(short(t),{})]])
def look(j):
    """🔎️ The files of the stage, and why it must go alone; asked once for each sum."""
    s=total(j["stage"]);d=read(S+j["stage"]+"/stage.json") or {};b=d.get("bases") or {};why=None
    if d.get("deletes"):why="deletes files"
    elif any(sha(LIVE+"/"+p) not in(v,sha(S+j["stage"]+"/tree/"+p)) for p,v in b.items()):why="does not fit live"
    else:
        if j.get("reached",[None])[0]!=s and (o:=REACHED.get((j["stage"],s))) is not None:j["reached"]=[s,o]
        if j.get("reached",[None])[0]!=s:j["reached"]=[s,subprocess.run([sys.executable,"-I",REACH,j["stage"]],capture_output=True,text=True,cwd=LIVE if os.path.isdir(LIVE) else "/").stdout.startswith("clean")];REACHED[(j["stage"],s)]=j["reached"][1];write(J+j["id"]+".json",j)
        if not j["reached"][1]:why="reach not clean"
    return set(b),why
def together(wait,files,names,free_long=True):
    """🚌️ The runs of the next turn, by the rules above."""
    rank=lambda j:(not j.get("first"),place(j,names) if j.get("first") else 0,longest(j,files)>=LONG,plain(j),place(j,names));wait=sorted(wait,key=rank)
    if not wait:return []
    with ThreadPoolExecutor(6) as pool:list(pool.map(look,{j["stage"]:j for j in wait if j.get("reached",[None])[0]!=total(j["stage"])}.values()))
    head=wait[0]
    if longest(head,files)>=LONG and not head.get("first"):return [head] if free_long else []
    taken,why=look(head)
    if head.get("alone") or why:return [head]
    out=[head];tests=set(head["tests"])
    for j in wait[1:]:
        if j.get("alone") or plain(j)!=plain(head) or longest(j,files)>=LONG or len(tests|set(j["tests"]))>MOST:continue
        mine,why=look(j)
        if why or mine&taken and j["stage"] not in {x["stage"] for x in out}:continue
        out.append(j);taken|=mine;tests|=set(j["tests"])
    return out
def detach(command,log,env,cwd):
    """🪂️ Starts a command two steps away: a session of its own and launchd as parent. Gives its number back."""
    r,w=os.pipe();pid=os.fork()
    if pid:
        os.close(w);os.waitpid(pid,0);n=int(os.read(r,32) or 0);os.close(r);return n
    os.setsid();p=os.fork()
    if p:os.write(w,str(p).encode());os._exit(0)
    os.close(r);os.close(w);f=os.open(log,os.O_CREAT|os.O_WRONLY|os.O_APPEND,0o600);z=os.open(os.devnull,os.O_RDONLY);os.dup2(z,0);os.dup2(f,1);os.dup2(f,2);os.chdir(cwd);os.execvpe(command[0],command,env)
def lay(name,group):
    bases={};shutil.rmtree(S+name,ignore_errors=True) if name.startswith("shared-") and name.endswith("-CHECK-ONLY-stage") else None
    for j in {x["stage"]:x for x in group}.values():
        for p,v in json.load(open(S+j["stage"]+"/stage.json",encoding="utf8"))["bases"].items():os.makedirs(os.path.dirname(S+name+"/tree/"+p),exist_ok=True);shutil.copyfile(S+j["stage"]+"/tree/"+p,S+name+"/tree/"+p);bases[p]=v
    write(S+name+"/stage.json",dict(version=1,id=name,lane="agent",title="CHECK ONLY, never landed: runs that share a turn: "+", ".join(sorted({j["stage"] for j in group})),bases=bases,deletes=[]))
def start(group,files):
    i=f"shared-{int(time.time())}-{os.urandom(2).hex()}";stage=group[0]["stage"] if len({j["stage"] for j in group})==1 else i+"-CHECK-ONLY-stage"
    if stage.startswith(i):lay(stage,group)
    tests=sorted({t for j in group for t in j["tests"]});env={k:v for k,v in os.environ.items() if k in("HOME","PATH","USER","LANG","LC_ALL","TMPDIR","SHELL","LOGNAME") or k.startswith(("LIGHT_TURNS","KEEPER_"))};env.update(GROUP=str(GROUP),BOUNDED_MEMORY=str(memory(tests,files,max(int(j.get("env",{}).get("BOUNDED_MEMORY",0)) for j in group))))
    t=dict(id=i,stage=stage,jobs=[j["id"] for j in group],sums={j["id"]:total(j["stage"]) for j in group},tests=tests,memory=env["BOUNDED_MEMORY"],long=any(longest(j,files)>=LONG for j in group),began=time.time());write(B+i+".json",t)
    for j in group:j.update(turn=i,tries=j.get("tries",0)+1,pid=None);write(J+j["id"]+".json",j)
    t["pid"]=detach([sys.executable,"-I",os.path.abspath(__file__),"turn",i],B+i+".log",env,LIVE if os.path.isdir(LIVE) else "/");time.sleep(.3);t["born"]=born(t["pid"],True);write(B+i+".json",t)
def spoils(whole,text,run):
    """🎯️ What spoils this run of a shared turn: live moving under the copy only when it met a file this run loads (`[moved] <run> yes|no` of moved-by-run.py; without such a line it counts for all); a file loaded from live itself likewise (`[copied]`)."""
    mark={"live moved under the copy":"moved","a loaded file is live's":"copied"};return [w for w in whole if w not in mark or f"[{mark[w]}] {run} no" not in text]
def skipped(lines):
    """🙈️ What a verdict has to say about tests that did not run: nothing, or ` | N SKIPPED, shown by no run`, so that green never hides them."""
    n=sum(int(x) for l in lines if l.startswith("[check]") for x in re.findall(r"\b(\d+) (?:skip|todo)\b",l));return f" | {n} SKIPPED, shown by no run" if n else ""
def turn(i):
    """🧾️ Runs one shared turn and gives each run its own verdict from the common log."""
    t=read(B+i+".json");exit_=subprocess.call(["sh",RUN,t["stage"],*t["tests"]]);text=body(B+i+".log");last=next((l for l in reversed(text.split("\n")) if l.startswith("OFFICIAL")),None);got={m[2].strip():(int(m[1]),m[0]) for m in re.finditer(r"^\[check\] exit (\d+),.*?((?:🧰️|✏️|\S*/)\S.*)$",text,re.M)}
    whole=[r for r in("live moved under the copy","a loaded file is live's","links not checked","reach not known","a program was refused live's text") if last and r in last];alone=len(t["jobs"])==1
    for k in t["jobs"]:
        j=read(J+k+".json")
        if not j or os.path.exists(J+k+".result"):continue
        red=[x for x in j["tests"] if got.get(x,(0,))[0]];none=[x for x in j["tests"] if x not in got];lines=[got[x][1] for x in j["tests"] if x in got]+[l for l in text.split("\n") if l.startswith("(fail)")]*bool(red)
        with open(J+k+".log","a",encoding="utf8") as f:f.write(f"[keeper] turn {i} with {len(t['jobs'])} runs, whole log {B+i}.log\n"+"\n".join(lines)+"\n"+("\n".join(l for l in text.split("\n") if l.startswith(("[live]","[slot]")) or " logs /" in l))+"\n")
        whole_=spoils(whole,text,k)
        if alone:word=last
        elif none or red and not plain(j):
            j.update(alone=True,turn=None);write(J+k+".json",j);continue
        else:word=f"OFFICIAL {'no' if red or whole_ else 'yes'} | {j['stage']} | "+("; ".join([f"{len(red)} of {len(j['tests'])} files red"]*bool(red)+whole_) or f"{len(j['tests'])} files")+f" (shared turn {i})"
        word=word and word+skipped(lines)
        if alone and word is None and j.get("tries",0)<4 and "nothing ran" not in text and "Nothing ran" not in text and exit_>128:j.update(turn=None);write(J+k+".json",j);continue
        with open(J+k+".log","a",encoding="utf8") as f:f.write((word or f"no verdict, exit {exit_}")+"\n")
        write(J+k+".result",dict(exit=exit_ if alone else int(bool(red)),official=word,sum=t["sums"][k],same=t["sums"][k]==total(j["stage"])==j["sum"],began=t["began"],ended=time.time(),turn=i,runs=len(t["jobs"])))
    if t["stage"].startswith("shared-") and t["stage"].endswith("-CHECK-ONLY-stage"):shutil.rmtree(S+t["stage"],ignore_errors=True)
def give_back():
    """↩️ Runs of the earlier keeper that are started one by one and only wait for a turn: ended and put back among the waiting."""
    for j in jobs():
        if state(j)=="runs" and not j.get("turn") and lives(j) and "[time]" not in body(J+j["id"]+".log"):
            try:os.killpg(os.getpgid(j["pid"]),signal.SIGTERM)
            except ProcessLookupError:pass
            j.update(pid=None,tries=0);write(J+j["id"]+".json",j)
def passes():
    """🎫️ The stages that may go although the line is paused, in their order; nothing when it is not paused."""
    if not os.path.exists(D+"/quiet"):return None
    try:return [n for n in (l.split("#")[0].strip() for l in open(D+"/quiet-pass",encoding="utf8")) if n]
    except OSError:return []
def records(old):
    """🧷️ The known times and peaks, or the last ones when they cannot be read: the line never stops because of its own book-keeping."""
    try:return known()
    except Exception as e:print(time.strftime("%T"),"the records could not be read, the last ones stay:",repr(e),flush=True);return old
ASKED=[0.0]
def calm():
    """🌡️ Whether a new turn may begin by the load of the hub (`hub-calm.py`, the same figure for everybody)."""
    if os.environ.get("KEEPER_ANY_LOAD"):return True
    if time.time()<ASKED[0]:return False
    ok=subprocess.run([sys.executable,"-I",H+"/hub-calm.py"],capture_output=True).returncode==0;ASKED[0]=0 if ok else time.time()+45;return ok
HURRY=[0.0]
def urgent(wait):
    """🚑️ The first waiting run whose stage stands in `light-turns/urgent` (`<stage> # whose word and why`, by the coordinating session alone), when the hub is calm enough for what is urgent: below 300 ms instead of 250."""
    try:rows={l.split("#",1)[0].strip():l.split("#",1)[1].strip() for l in open(D+"/urgent",encoding="utf8") if "#" in l and l.split("#",1)[1].strip().startswith("coordinating session")}
    except OSError:return None
    j=next((j for s in rows for j in wait if j["stage"]==s),None)
    if j is None or time.time()<HURRY[0]:return None
    HURRY[0]=time.time()+45;return j if subprocess.run([sys.executable,"-I",H+"/hub-calm.py"],capture_output=True,env={**os.environ,"SEMIO_HUB_URGENT":rows[j["stage"]]}).returncode==0 else None
def keep():
    f=open(D+"/keeper.lock","a+")
    try:fcntl.flock(f,fcntl.LOCK_EX|fcntl.LOCK_NB)
    except BlockingIOError:return
    give_back();idle=0;own=os.stat(os.path.abspath(__file__)).st_mtime_ns;files=records({});fresh=time.time()
    while idle<720:
        if os.stat(os.path.abspath(__file__)).st_mtime_ns!=own:f.close();os.execv(sys.executable,[sys.executable,"-I",os.path.abspath(__file__),"keeper"])
        if time.time()-fresh>120:files=records(files);fresh=time.time()
        on=[t for t in every(B) if lives(t)];queued=[t for t in on if "[time]" not in body(B+t["id"]+".log")];wait=[j for j in jobs() if state(j)=="waits"];named=passes()
        if named is not None:queued=[t for t in on if t["stage"] in named];wait=[j for j in wait if j["stage"] in named]
        if wait and len(queued)<AHEAD-1 and (named is not None or len(on)<SIDE and calm()):
            group=together(wait,files,order(),not any(t["long"] for t in on)) if named is None else [min(wait,key=lambda j:(named.index(j["stage"]),j["added"]))]
            if group:start(group,files)
        elif named is None and wait and not on:
            j=urgent(wait)
            if j:start([j],files)
        idle=0 if on or wait else idle+1;time.sleep(float(os.environ.get("KEEPER_REST") or 5))
def keeper():
    if os.environ.get("KEEPER_NONE"):return
    env=dict(os.environ);env.pop("LIGHT_TURN",None);detach([sys.executable,"-I",os.path.abspath(__file__),"keeper"],D+"/keeper.log",env,"/")
def add(a):
    env={};again=alone=False;tests=[];stage=None
    while a:
        x=a.pop(0)
        if x=="--memory":env["BOUNDED_MEMORY"]=int(a.pop(0))
        elif x=="--parallel":a.pop(0)
        elif x=="--again":again=True
        elif x=="--alone":alone=True
        elif x=="--list":tests+=[l.strip() for l in open(a.pop(0),encoding="utf8") if l.strip()]
        elif stage is None:stage=x
        else:tests.append(x)
    assert stage and tests and os.path.isfile(S+stage+"/stage.json"),"a stage and its test files, please";tests=sorted({os.path.normpath(x) for x in tests});s=total(stage);same=[j for j in jobs() if j["stage"]==stage and j["sum"]==s and j["tests"]==tests];lost=[t for t in tests if not os.path.isfile(S+stage+"/tree/"+t) and not os.path.isfile(LIVE+"/"+t)]
    if lost:print("no such test file, paths begin at the root of the checkout:",*lost[:4]);return 4
    if same and not again:print("there already:",same[-1]["id"],state(same[-1]));return 1
    if any(state(j) in("waits","runs") for j in same):print("still under way:",same[-1]["id"]);return 1
    i=f"{re.sub(r'[^A-Za-z0-9._-]','_',stage)}-{s[:8]}-{time.time_ns()//10**6}";write(J+i+".json",dict(id=i,stage=stage,sum=s,tests=tests,env=env,alone=alone,added=time.time()));print("taken",i,len(tests),"files");keeper();return 0
def first(part):
    """🥇️ Puts one waiting run before all others, whatever its kind (a red side that a landing waits for)."""
    for j in jobs():
        if part in j["id"] and state(j)=="waits":j["first"]=True;write(J+j["id"]+".json",j);print("goes first:",j["id"])
def drop(part):
    for j in jobs():
        if (j["stage"]==part or part in j["id"]) and state(j)!="ended":
            if state(j)=="runs":print("is in a turn, not dropped:",j["id"]);continue
            os.rename(J+j["id"]+".json",J+j["id"]+".json.withdrawn");print("dropped",j["id"])
def show():
    names=order();files=(read(D+"/known.json") or {"files":{}})["files"];rank=lambda j:({"runs":0,"waits":1,"cut off":2,"ended":3}[state(j)],not j.get("first"),longest(j,files)>=LONG,plain(j),place(j,names))
    for j in sorted(jobs(),key=rank):
        r=result(j) or {};print(state(j),j["id"],f"{len(j['tests'])} files",(r.get("official") or f"exit {r['exit']}")+("" if r.get("same") else " | THE STAGE CHANGED") if r else f"tries {j.get('tries',0)}"+(f", turn {j['turn']}"+("" if begun(body(B+j["turn"]+".log")) else ", NOT BEGUN, waits for its start") if state(j)=="runs" and j.get("turn") else "")+(", alone" if j.get("alone") else ""),sep=" | ")
def rate():
    """📈️ Results of the last hour: runs and test files, by the keeper's records and by all result folders."""
    now=time.time();r=[x for n in os.listdir(J) if n.endswith(".result") for x in [read(J+n)] if x and now-x["ended"]<3600];d=[];tmp=(os.environ.get("TMPDIR") or tempfile.gettempdir()).rstrip("/")
    for p in glob.glob(tmp+"/parallel.*"):
        e=[f for f in glob.glob(p+"/*.exit") if now-os.path.getmtime(f)<3600]
        if e:d.append(len(e))
    print(time.strftime("%T"),f"last hour: {len(r)} results by the keeper in {len({x.get('turn') or x['began'] for x in r})} turns; all light runs together: {len(d)} turns, {sum(d)} test files")
def test():
    assert not begun("") and not begun("[light] waiting for a turn, 1 before this one (5 files)\n[light] nothing starts now: x\n") and begun("[light] waiting for a turn, 1 before\n[slot] a\n")
    gone=subprocess.Popen(["true"]);gone.wait();assert not lives(dict(pid=gone.pid,born="")) and lives(dict(pid=os.getpid(),born=born(os.getpid(),True))),"a program that ended before its start time was read does not live"
    with tempfile.TemporaryDirectory() as d:
        d=os.path.realpath(d);os.makedirs(d+"/turns");os.makedirs(d+"/live/x");os.makedirs(d+"/tmp");open(d+"/live/x/m","w").write("old");open(d+"/reach.py","w").write("import sys;print('STOP' if sys.argv[1].startswith('native') else 'clean')")
        def stage(n,files):
            for p in files:os.makedirs(os.path.dirname(f"{d}/{n}/tree/{p}"),exist_ok=True);open(f"{d}/{n}/tree/{p}","w").write(n)
            open(f"{d}/{n}/stage.json","w").write(json.dumps({"bases":{p:sha(d+"/live/"+p) for p in files}}))
        stage("a-stage",["x/a","t/a.ts","t/a2.ts","x/m2"]);stage("b-stage",["x/b","t/b.ts"]);stage("c-stage",["x/a","t/c.ts"]);stage("d-red-CHECK-ONLY-stage",["t/d.ts"]);stage("native-stage",["x/n","t/n.ts"]);stage("e-stage",["x/e","t/e.ts"]);stage("long-stage",["x/l","t/l.ts"])
        open(d+"/run.sh","w").write(f'''s=$1;shift;echo "$s $*" >> {d}/began;echo "[time] copy done";while [ ! -e {d}/free ];do sleep .05;done
for t in "$@";do c=0;case "$t" in t/d.ts)c=1;;t/b.ts)[ -e {d}/b-is-well ]||c=1;;esac;echo "[check] exit $c,  1 pass x/../$t" | sed "s#x/../##";[ $c = 0 ]||bad=1;done
[ -z "$bad" ] && echo "OFFICIAL yes | $s | $# files" || echo "OFFICIAL no | $s | exit 1";exit ${{bad:-0}}''')
        env={**os.environ,"KEEPER_STAGES":d+"/","LIGHT_TURNS":d+"/turns","KEEPER_RUN":d+"/run.sh","KEEPER_REACH":d+"/reach.py","KEEPER_LIVE":d+"/live","KEEPER_REST":".2","KEEPER_NONE":"1","KEEPER_ANY_LOAD":"1","KEEPER_SIDE":"9","TMPDIR":d+"/tmp"};me=[sys.executable,"-I",os.path.abspath(__file__)];say=lambda *a:subprocess.run(me+list(a),env=env,capture_output=True,text=True)
        def until(f,why):
            end=time.time()+60
            while not f():assert time.time()<end,(why,say("status").stdout,body(d+"/turns/keeper.log")[-600:]);time.sleep(.1)
        open(d+"/turns/known.json","w").write("") if False else None;say("status");write(d+"/turns/known.json",{"version":2,"seen":[],"files":{short("t/l.ts"):{"at":1,"seconds":999,"peak":1000}}});open(d+"/turns/order","w").write("long\nb\na\n")
        for n in("a-stage","b-stage","c-stage","d-red-CHECK-ONLY-stage","native-stage","e-stage","long-stage"):assert say("add",n,"t/"+n.split("-")[0][0]+".ts").returncode==0,n
        open(d+"/live/x/m2","w").write("a-stage");assert say("add","a-stage","t/a2.ts").returncode==0;assert say("add","a-stage","t/a.ts").returncode==1,"never twice";assert say("add","a-stage","x/../t/a.ts").returncode==1,"a path with .. is the same file";assert say("add","a-stage","t/none.ts").returncode==4
        chat=subprocess.Popen(["sh","-c",'"$0" -I "$1" keep; sleep 60',sys.executable,os.path.abspath(__file__)],env={**env,"KEEPER_NONE":""},start_new_session=True);began=lambda:body(d+"/began").strip().split("\n");until(lambda:began()[0]!="","a turn begins")
        assert began()[0].startswith("shared-") and began()[0].split()[1:]==["t/a.ts","t/a2.ts","t/b.ts","t/e.ts"],("the same stage twice, one with a file that is live already, no shared file, no native one, no red side, no long one",began());os.killpg(chat.pid,9);chat.wait();time.sleep(.6);assert say("status").stdout.count("runs |")>=4,"the end of the chat ends no turn"
        open(d+"/free","w").close();until(lambda:say("status").stdout.count("ended |")==7 or "b-stage" in " ".join(began()[1:]),"b goes again alone");until(lambda:sum(l.startswith("b-stage") for l in began())==1,"a red file is repeated alone");until(lambda:say("status").stdout.count("ended |")==8,"all end")
        assert skipped(["[check] exit 0,  20 pass 1 skip 0 fail x","[check] exit 0,  3 pass 0 fail y","[check] exit 0,  3 pass 2 todo 0 fail z"])==" | 3 SKIPPED, shown by no run" and skipped(["[check] exit 0,  3 pass 0 skip 0 fail y","(fail) 4 skip"])==""
        out=say("status").stdout;line=lambda n:next(l for l in out.split("\n") if f"| {n}-" in l);assert "OFFICIAL yes" in line("a-stage") and "shared turn" in line("a-stage") and "OFFICIAL yes" in line("e-stage"),out;assert "OFFICIAL no | b-stage" in line("b-stage"),"the red one by its run alone";assert "OFFICIAL no" in line("d-red-CHECK-ONLY-stage") and sum("t/d.ts" in l for l in began())==1,"a red side is not repeated"
        assert any(l=="native-stage t/n.ts" for l in began()) and began()[-1]=="long-stage t/l.ts",("a stage with a stop goes alone, the long one last",began());assert next(t for t in every(d+"/turns/shared/") if t["stage"]=="long-stage")["memory"]=="1250";assert "CHANGED" not in out and not glob.glob(d+"/shared-*")
        for p in subprocess.run(["pgrep","-f",os.path.abspath(__file__)+" keeper"],capture_output=True,text=True).stdout.split():
            if d in subprocess.run(["ps","-Eww","-o","command=","-p",p],capture_output=True,text=True).stdout:os.kill(int(p),15)
        time.sleep(.5);assert say("add","d-red-CHECK-ONLY-stage","t/d.ts","--again").returncode==0 and say("add","e-stage","t/e.ts","--again").returncode==0
        import importlib.util;m=importlib.util.spec_from_file_location("k",os.path.abspath(__file__));os.environ.update({k:env[k] for k in env if k.startswith("KEEPER_") or k=="LIGHT_TURNS"});k=importlib.util.module_from_spec(m);m.loader.exec_module(k);w=lambda:[j for j in k.jobs() if k.state(j)=="waits"];
        assert len(w())==2 and k.together(w(),{},[])[0]["stage"]=="e-stage";say("first",[j for j in w() if j["stage"].startswith("d")][0]["id"]);assert k.together(w(),{},[])[0]["stage"].startswith("d-red"),"a red side a landing waits for"
        n=len(began());open(d+"/turns/quiet","w").close();open(d+"/turns/quiet-pass","w").write("e-stage # word\n");subprocess.run(me+["keep"],env={**env,"KEEPER_NONE":""});until(lambda:len(began())==n+1,"the named one goes although the line is paused");time.sleep(1.5);assert began()[n:]==["e-stage t/e.ts"],("nobody else",began()[n:]);os.unlink(d+"/turns/quiet");until(lambda:len(began())==n+2,"then the rest");os.environ.pop("KEEPER_NONE",None)
        for p in subprocess.run(["pgrep","-f",os.path.abspath(__file__)+" keeper"],capture_output=True,text=True).stdout.split():
            if d in subprocess.run(["ps","-Eww","-o","command=","-p",p],capture_output=True,text=True).stdout:os.kill(int(p),15)
        assert k.spoils(["live moved under the copy","links not checked"],"x\n[moved] a-1 no | [live] 3 files\n[moved] b-1 yes | y","a-1")==["links not checked"] and k.spoils(["live moved under the copy"],"[moved] a-1 no","b-1")==["live moved under the copy"] and k.spoils(["a loaded file is live's"],"[copied] a-1 no | x\n[moved] b-1 no","a-1")==[] and k.spoils(["a loaded file is live's"],"[copied] a-1 no | x\n[moved] b-1 no","b-1")==["a loaded file is live's"]
        r=d+"/tmp/parallel.over";os.makedirs(r);open(r+"/aa.log","w").close();open(r+"/bb.log","w").close();open(r+"/bb.exit","w").write("0");open(r+"/booking.1","w").write("[bounded] ENDED: 1043 MB in use, limit 1030 | x\n");os.utime(r+"/bb.exit",(1,1));os.environ["TMPDIR"]=d+"/tmp";k.short=lambda x:x;known=k.known();assert known["aa"]["over"]==1043 and "over" not in known["bb"],known;q=d+"/tmp/parallel.again";os.makedirs(q);open(q+"/aa.log","w").write("Ran 1 test across 1 file. [2.50s]");open(q+"/aa.exit","w").write("0");open(q+"/booking.1","w").write("[bounded] exit 0, peak 900 MB of 2048, 3 s\n");os.utime(q+"/aa.exit",(9,9));known=k.known();assert known["aa"]["seconds"]==2.5 and known["aa"]["over"]==1043,known;j={"x":{"at":1}};broken=k.known;k.known=lambda:1/0;assert k.records(j)==j;k.known=broken
        assert k.memory(["aa"],{"aa":{"peak":824,"over":1043}})==1564 and k.memory(["aa"],{"aa":{"peak":824}})==1030 and k.memory(["aa"],{"aa":{"peak":824}},2048)==2048 and k.memory(["x"],{})==768
    print("passes")
if __name__=="__main__":
    a=sys.argv[1:];os.makedirs(J,exist_ok=True);os.makedirs(B,exist_ok=True)
    if a==["--test"]:test()
    elif a[:1]==["add"]:sys.exit(add(a[1:]))
    elif a[:1]==["apart"]:print("number",detach(["/bin/sh","-c",'"$@"; echo "EXIT $?"',"apart",*a[2:]],os.path.abspath(a[1]),{**os.environ,"LIGHT_KEEPER":"apart"},LIVE))
    elif a==["status"]:show()
    elif a==["rate"]:rate()
    elif a==["keep"]:keeper()
    elif a==["keeper"]:keep()
    elif a[:1]==["turn"]:turn(a[1])
    elif a[:1]==["drop"]:drop(a[1])
    elif a[:1]==["first"]:first(a[1])
    else:sys.exit(__doc__)

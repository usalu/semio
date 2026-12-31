#!/usr/bin/env python3
"""🪫️ light-keeper.py: the light line belongs to this program and no more to a chat. A run is a file in `~/.local/share/semio/light-turns/jobs`; one keeper, detached from every chat (own session, parent launchd), starts the first AHEAD of them in the place that `light-turns/order` gives (and one with a better place than a started one at once, because started runs may still wait for a turn), each again in a session of its own, so that neither the end of a chat nor of the keeper ends a run. A run cut off without a result (restart of the machine) starts again by itself, twice at most. The same stage with the same sum and the same test files is never taken twice; `--again` asks for it on purpose.
Usage: add <stage> [--memory MB] [--parallel n] [--again] (<test file>... | --list <file>) | drop <stage> (only one that waits) | apart <log> <command>... (any other command, just as detached; its last line is EXIT <number>) | status | keep (starts the keeper, also done by add and status) | --test"""
import fcntl,hashlib,json,os,re,subprocess,sys,time
H=os.path.dirname(os.path.abspath(__file__));S=os.environ.get("KEEPER_STAGES") or os.path.expanduser("~/.local/share/semio/");D=os.environ.get("LIGHT_TURNS") or S+"light-turns";J=D+"/jobs/";LIVE=os.path.expanduser("~/Documents/semio");AHEAD=4
RUN=os.environ.get("KEEPER_RUN") or H+"/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/parallel-stage-test.sh"
def write(p,d):
    with open(p+f".{os.getpid()}","w",encoding="utf8") as f:json.dump(d,f,ensure_ascii=False,indent=1)
    os.replace(p+f".{os.getpid()}",p)
def jobs():
    out=[]
    for n in sorted(os.listdir(J)):
        if n.endswith(".json"):
            try:out.append(json.load(open(J+n,encoding="utf8")))
            except (OSError,ValueError):pass
    return out
def total(stage):
    t=hashlib.sha256();b=S+stage+"/tree/"
    for p in sorted(os.path.join(a,f) for a,_,fs in os.walk(b) for f in fs if not f.startswith("._")):t.update((p[len(b):]+"\0"+hashlib.sha256(open(p,"rb").read()).hexdigest()+"\n").encode())
    return t.hexdigest()[:16]
def runs(j):
    """💓️ Whether the program of this run still lives: its number and its start time, so a number used again does not count."""
    return bool(j.get("pid")) and subprocess.run(["ps","-o","lstart=","-p",str(j["pid"])],capture_output=True,text=True).stdout.strip()==j.get("born")
def result(j):
    try:return json.load(open(J+j["id"]+".result"))
    except (OSError,ValueError):return None
def place(j):
    names=[]
    try:names=[l.split("#")[0].strip() for l in open(D+"/order",encoding="utf8")]
    except OSError:pass
    names=[n for n in names if n];at=next((i for i,n in enumerate(names) if j["stage"].startswith(n)),len(names));return(at,len(j["tests"]),j["added"])
def state(j):
    r=result(j)
    return "ended" if r else "runs" if runs(j) else "cut off" if j.get("tries",0)>=3 else "waits"
def detach(command,log,env,cwd):
    """🪂️ Starts a command two steps away: a session of its own and launchd as parent. Gives its number back."""
    r,w=os.pipe();pid=os.fork()
    if pid:
        os.close(w);os.waitpid(pid,0);n=int(os.read(r,32) or 0);os.close(r);return n
    os.setsid();p=os.fork()
    if p:os.write(w,str(p).encode());os._exit(0)
    os.close(r);os.close(w);f=os.open(log,os.O_CREAT|os.O_WRONLY|os.O_APPEND,0o600);z=os.open(os.devnull,os.O_RDONLY);os.dup2(z,0);os.dup2(f,1);os.dup2(f,2);os.chdir(cwd);os.execvpe(command[0],command,env)
def start(j):
    env={k:v for k,v in os.environ.items() if k in("HOME","PATH","USER","LANG","LC_ALL","TMPDIR","SHELL","LOGNAME") or k.startswith(("LIGHT_TURNS","KEEPER_"))};env.update({k:str(v) for k,v in j.get("env",{}).items()})
    j["log"]=J+j["id"]+".log";j["tries"]=j.get("tries",0)+1;j["started"]=time.time()
    j["pid"]=detach([sys.executable,"-I",os.path.abspath(__file__),"run",j["id"]],j["log"],env,LIVE if os.path.isdir(LIVE) else "/");time.sleep(.3);j["born"]=subprocess.run(["ps","-o","lstart=","-p",str(j["pid"])],capture_output=True,text=True).stdout.strip();write(J+j["id"]+".json",j)
def run(i):
    j=json.load(open(J+i+".json",encoding="utf8"));before=total(j["stage"]);began=time.time();r=subprocess.call(["sh",RUN,j["stage"],*j["tests"]]);text=open(J+i+".log",encoding="utf8",errors="replace").read().split("\n");last=next((l for l in reversed(text) if l.startswith("OFFICIAL")),None)
    write(J+i+".result",dict(exit=r,official=last,sum=before,same=before==total(j["stage"])==j["sum"],began=began,ended=time.time()))
def keep():
    f=open(D+"/keeper.lock","a+")
    try:fcntl.flock(f,fcntl.LOCK_EX|fcntl.LOCK_NB)
    except BlockingIOError:return
    idle=0;own=os.stat(os.path.abspath(__file__)).st_mtime_ns
    while idle<720:
        if os.stat(os.path.abspath(__file__)).st_mtime_ns!=own:f.close();os.execv(sys.executable,[sys.executable,"-I",os.path.abspath(__file__),"keeper"])
        all_=jobs();on=[j for j in all_ if state(j)=="runs"];wait=sorted((j for j in all_ if state(j)=="waits"),key=place)
        last=max(map(place,on),default=None)
        for i,j in enumerate(wait):
            if len(on)+i<AHEAD or last is not None and place(j)<last and i<AHEAD:start(j)
        idle=0 if on or wait else idle+1;time.sleep(float(os.environ.get("KEEPER_REST") or 5))
def keeper():
    if os.environ.get("KEEPER_NONE"):return
    env=dict(os.environ);env.pop("LIGHT_TURN",None);detach([sys.executable,"-I",os.path.abspath(__file__),"keeper"],D+"/keeper.log",env,"/")
def add(a):
    env={};again=False;tests=[];stage=None
    while a:
        x=a.pop(0)
        if x=="--memory":env["BOUNDED_MEMORY"]=int(a.pop(0))
        elif x=="--parallel":env["PARALLEL"]=int(a.pop(0))
        elif x=="--again":again=True
        elif x=="--list":tests+=[l.strip() for l in open(a.pop(0),encoding="utf8") if l.strip()]
        elif stage is None:stage=x
        else:tests.append(x)
    assert stage and tests and os.path.isfile(S+stage+"/stage.json"),"a stage and its test files, please";tests=sorted(set(tests));s=total(stage);same=[j for j in jobs() if j["stage"]==stage and j["sum"]==s and j["tests"]==tests]
    if same and not again:print("there already:",same[-1]["id"],state(same[-1]));return 1
    if any(state(j) in("waits","runs") for j in same):print("still under way:",same[-1]["id"]);return 1
    i=f"{re.sub(r'[^A-Za-z0-9._-]','_',stage)}-{s[:8]}-{int(time.time())}";write(J+i+".json",dict(id=i,stage=stage,sum=s,tests=tests,env=env,added=time.time()));print("taken",i,len(tests),"files");keeper();return 0
def show():
    for j in sorted(jobs(),key=lambda j:({"runs":0,"waits":1,"cut off":2,"ended":3}[state(j)],place(j))):
        r=result(j) or {};print(state(j),j["id"],f"{len(j['tests'])} files",(r.get("official") or f"exit {r['exit']}")+("" if r.get("same") else " | THE STAGE CHANGED") if r else f"tries {j.get('tries',0)}",sep=" | ")
def test():
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        for n in("a-stage","b-stage"):os.makedirs(f"{d}/{n}/tree");open(f"{d}/{n}/tree/x","w").write(n);open(f"{d}/{n}/stage.json","w").write("{}")
        os.makedirs(d+"/turns");open(d+"/turns/order","w").write("b\na\n");open(d+"/run.sh","w").write(f'echo "$1" >> {d}/began; while [ ! -e {d}/free ]; do sleep .1; done; echo "OFFICIAL yes | $1"\n')
        env={**os.environ,"KEEPER_STAGES":d+"/","LIGHT_TURNS":d+"/turns","KEEPER_RUN":d+"/run.sh","KEEPER_REST":".2","KEEPER_NONE":"1"};me=[sys.executable,"-I",os.path.abspath(__file__)];say=lambda *a,**k:subprocess.run(me+list(a),env={**env,**k},capture_output=True,text=True)
        assert say("add","a-stage","t1.ts").returncode==0 and say("add","b-stage","t2.ts","t1.ts").returncode==0;assert say("add","a-stage","t1.ts").returncode==1,"never twice"
        chat=subprocess.Popen(["sh","-c",f'"$0" -I "$1" keep; sleep 60',sys.executable,os.path.abspath(__file__)],env={**env,"KEEPER_NONE":""},start_new_session=True);end=time.time()+30
        while time.time()<end and (not os.path.exists(d+"/began") or len(open(d+"/began").read().split())<2):time.sleep(.1)
        assert open(d+"/began").read().split()[0]=="b-stage","the order file decides";os.killpg(chat.pid,9);chat.wait();time.sleep(1);assert say("status").stdout.count("runs")==2,"the end of the chat ends no run"
        for n in("c","d","e"):os.makedirs(f"{d}/{n}-stage/tree");open(f"{d}/{n}-stage/tree/x","w").write(n);open(f"{d}/{n}-stage/stage.json","w").write("{}");say("add",n+"-stage","t1.ts")
        end=time.time()+30
        while time.time()<end and len(open(d+"/began").read().split())<4:time.sleep(.1)
        os.makedirs(d+"/z-stage/tree");open(d+"/z-stage/stage.json","w").write("{}");open(d+"/turns/order","w").write("z\nb\na\n");say("add","z-stage","t1.ts");end=time.time()+30
        while time.time()<end and "z-stage" not in open(d+"/began").read():time.sleep(.1)
        assert open(d+"/began").read().split()[-1]=="z-stage","a better place does not wait behind started runs";open(d+"/free","w").close();end=time.time()+30
        while time.time()<end and say("status").stdout.count("OFFICIAL yes")<6:time.sleep(.2)
        out=say("status").stdout;assert out.count("ended")==6 and out.count("OFFICIAL yes")==6 and "CHANGED" not in out,out
        k=subprocess.run(["pgrep","-f",os.path.abspath(__file__)+" keeper"],capture_output=True,text=True).stdout.split()
        for p in k:
            if d in subprocess.run(["ps","-Eww","-o","command=","-p",p],capture_output=True,text=True).stdout:os.kill(int(p),15)
    print("passes")
if __name__=="__main__":
    a=sys.argv[1:];os.makedirs(J,exist_ok=True)
    if a==["--test"]:test()
    elif a[:1]==["add"]:sys.exit(add(a[1:]))
    elif a[:1]==["apart"]:print("number",detach(["/bin/sh","-c",'"$@"; echo "EXIT $?"',"apart",*a[2:]],os.path.abspath(a[1]),{**os.environ,"LIGHT_KEEPER":"apart"},LIVE))
    elif a==["status"]:keeper();show()
    elif a==["keep"]:keeper()
    elif a==["keeper"]:keep()
    elif a[:1]==["run"]:run(a[1])
    elif a[:1]==["drop"]:
        for j in jobs():
            if j["stage"]==a[1] and state(j)=="waits":os.unlink(J+j["id"]+".json");print("dropped",j["id"])
    else:sys.exit(__doc__)

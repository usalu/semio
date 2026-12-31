#!/usr/bin/env python3
"""🎟️ Lets at most three official light runs work at a time on this machine (WIDTH; main session, 30 December, 21:50): three once its sync has run for 30 minutes without a restart, no beat of the sync in the last two minutes was older than 3 seconds, more than 8 GB are available and the memory guard is calm, else two; none starts while the sync is younger than 15 minutes or the file `quiet` lies in the folder of the turns. A waiting run notices a new text of this program or of `sync_age.py` and starts itself again with it, in its place. takes one of the locks, runs the command, gives the lock back when it ends. The run with the fewest test files goes first; who has waited 25 minutes goes before all others, so nobody starves; before those stand the stages named in `light-turns/order` (only on the word of the main session). Whoever waits says so once a minute. A run started below another one takes no second turn. Two runs of one stage never work at the same time: they share the copy, and laying it anew would take it away under the first. No run starts below 28 GiB of free disk. While `quiet` lies there, only a stage named in the file `quiet-pass` beside it goes (one name per line, on the word of the coordinating session, 31 December, 14:00): one at a time, always in turn 0, from 23.0 GiB of free disk on; it is ended below 22.5, and its free disk before, at the lowest and after is told. Usage: python3 -I light-turn.py <command> [arguments...] | --test"""
import fcntl,json,os,re,shutil,signal,subprocess,sys,tempfile,time
sys.dont_write_bytecode=True;sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));from sync_age import CALM,age,beat
D=os.environ.get("LIGHT_TURNS") or os.path.expanduser("~/.local/share/semio/light-turns");WIDTH=3;NARROW=2;LONGEST=float(os.environ.get("LIGHT_LONGEST") or 1500)
def front(command):
    """🥇️ The place of the run in the file `order` (one beginning of a stage name per line, only on the word of the main session), else nothing. Such a run stands before all others."""
    try:names=[l.split("#")[0].strip() for l in open(D+"/order")]
    except OSError:return None
    return next((i for i,n in enumerate(n for n in names if n) if any(c.startswith(n) for c in command)),None)
START=23552;STOP=23040;ROOM=28672
def named(stage):
    """🎫️ Whether this stage may go although the line is paused."""
    try:return bool(stage) and stage in [l.split("#")[0].strip() for l in open(D+"/quiet-pass",encoding="utf8")]
    except OSError:return False
def room():
    """💽️ Free disk in MiB where the copies lie; a test names a file with the figure."""
    if os.environ.get("LIGHT_FREE"):return int(open(os.environ["LIGHT_FREE"]).read())
    return shutil.disk_usage(D).free>>20
beats=[]
def steady():
    """💓️ Whether two minutes have been watched and no beat in them was older than 3 seconds."""
    now=time.time();return bool(beats) and now-beats[0][0]>=115 and max(a for w,a in beats if now-w<=120)<3
def watch():
    now=time.time();beats.append((now,beat()))
    while beats and now-beats[0][0]>125:beats.pop(0)
seen=[0,NARROW];level=[None,0]
def guard(d):
    """🛡️ The level of the memory guard; it is missing in the figures now and then, so its last word counts for three minutes."""
    now=(d.get("warden") or {}).get("level")
    if now:level[:]=[now,time.time()]
    return level[0] if time.time()-level[1]<180 else None
def width():
    """🌡️ How many turns stand open now, asked at most every ten seconds; two when the figures cannot be read. Bookings do not count: most of them are fingerprints that hold a quarter of what they book."""
    if os.environ.get("LIGHT_WIDTH"):return int(os.environ["LIGHT_WIDTH"])
    if time.time()-seen[0]>10:
        try:d=json.loads(subprocess.run(["repo","capacity","status","--json","--summary"],capture_output=True,text=True,timeout=10).stdout);room=d["availableMegabytes"]>8192 and guard(d) in("calm",None)
        except (OSError,ValueError,KeyError,TypeError,subprocess.TimeoutExpired):room=False
        old=age();seen[:2]=[time.time(),0 if old<CALM else WIDTH if old>=2*CALM and steady() and room else NARROW]
    return seen[1]
HERE=os.path.dirname(os.path.abspath(__file__))
def text():
    """🧾️ What tells one text of this program from another: the files it runs by and when they were changed."""
    try:return [(s.st_ino,s.st_mtime_ns) for s in map(os.stat,(os.path.abspath(__file__),HERE+"/sync_age.py"))]
    except OSError:return None
def renew(first,since,command):
    """♻️ Starts this waiting run again with the present text of the program when that changed and can be read; process, waiting time and place stay."""
    now=text()
    if now is None or now==first:return first
    try:
        for f in(os.path.abspath(__file__),HERE+"/sync_age.py"):compile(open(f,encoding="utf8").read(),f,"exec")
    except (OSError,SyntaxError,ValueError):return first
    sys.stdout.flush();os.execve(sys.executable,[sys.executable,"-I",os.path.abspath(__file__),*command],{**os.environ,"LIGHT_SINCE":str(since)})
def low():
    """🐢️ The priority of our runs as `sync_age.py` states it now, read when the turn comes and not when the waiting began."""
    import importlib,sync_age;return importlib.reload(sync_age).LOW
def main(command):
    if os.environ.get("LIGHT_TURN"):return subprocess.call(command)
    os.makedirs(D+"/line",exist_ok=True);held=None;told=0;files=sum(c.endswith((".ts",".tsx",".mts")) for c in command);since=int(os.environ.pop("LIGHT_SINCE","") or time.time_ns());first=text();at=next((i for i,c in enumerate(command) if c.endswith("parallel-stage-test.sh")),None);stage=re.sub(r"[^A-Za-z0-9._-]","_",command[at+1]) if at is not None and at+1<len(command) else os.environ.get("LIGHT_STAGE","");mine=None
    def stand():
        """🪧️ Where this run stands now: the order file is read at each look, so a new order reaches runs that wait already."""
        nonlocal mine
        place=front(command);now=f"{files:05d}-{since}-{os.getpid()}" if place is None else f"00000-{place+1}-{os.getpid()}"
        if mine is None:
            open(D+"/line/"+now,"w").close()
            for n in os.listdir(D+"/line"):
                if n!=now and n.endswith(f"-{os.getpid()}"):os.unlink(D+"/line/"+n)
        elif now!=mine:os.rename(D+"/line/"+mine,D+"/line/"+now)
        mine=now
    stand()
    def before():
        ahead=0;now=time.time_ns()
        for n in os.listdir(D+"/line"):
            c,at,pid=n.split("-")
            try:os.kill(int(pid),0)
            except ProcessLookupError:
                try:os.unlink(D+"/line/"+n)
                except FileNotFoundError:pass
                continue
            except PermissionError:pass
            rank=lambda c,at:(0 if now-int(at)>LONGEST*1e9 else 1,0 if now-int(at)>LONGEST*1e9 else int(c),int(at))
            ahead+=n!=mine and rank(c,at)<rank(*mine.split("-")[:2])
        return ahead
    def leave(n,_):raise SystemExit(128+n)
    for n in(signal.SIGTERM,signal.SIGINT,signal.SIGHUP):signal.signal(n,leave)
    try:
        while held is None:
            first=renew(first,since,command);stand();ahead=before();watch();quiet=os.path.exists(D+"/quiet");goes=quiet and named(stage);ahead=0 if goes else ahead
            if not ahead and (quiet and not goes or room()<(START if goes else ROOM) or not os.environ.get("LIGHT_WIDTH") and (width()==0 or beats[-1][1]>5)):ahead=-2
            if not ahead:
                for i in range(1 if goes else width()):
                    f=open(f"{D}/turn-{i}","a+")
                    try:fcntl.flock(f,fcntl.LOCK_EX|fcntl.LOCK_NB);held=f;break
                    except BlockingIOError:f.close()
            if held is not None and stage:
                own=open(f"{D}/stage-{stage}","a+")
                try:fcntl.flock(own,fcntl.LOCK_EX|fcntl.LOCK_NB)
                except BlockingIOError:own.close();held.close();held=None;ahead=-1
            if held is None:
                if time.time()-told>60:print("[light] another run of this stage is in its copy, waiting for its end" if ahead==-1 else "[light] nothing starts now: the machine is to be quiet (or too little disk is free: 28 GiB for an ordinary run, 23.0 for a named one), its sync has run for less than 15 minutes, or its last beat is older than 5 seconds" if ahead==-2 else f"[light] waiting for a turn, {ahead} before this one ({files} files)",flush=True);told=time.time()
                time.sleep(1)
    finally:
        try:os.unlink(D+"/line/"+mine)
        except FileNotFoundError:pass
    before_=low_=room() if goes else 0
    child=subprocess.Popen((["nice","-n","19"] if os.environ.get("LIGHT_WIDTH") else low())+command,start_new_session=True,env={**os.environ,"LIGHT_TURN":str(i)})
    def stop(n,_):
        try:os.killpg(child.pid,signal.SIGTERM)
        except ProcessLookupError:pass
    for n in(signal.SIGTERM,signal.SIGINT,signal.SIGHUP):signal.signal(n,stop)
    while goes:
        try:child.wait(1);break
        except subprocess.TimeoutExpired:
            now=room();low_=min(low_,now)
            if now<STOP:print(f"[light] ENDED: {now} MiB of free disk, below 22.5 GiB",flush=True);stop(0,0);break
    code=child.wait()
    if goes:print(f"[light] free disk in MiB: before {before_}, lowest {low_}, after {room()}",flush=True)
    return code if code>=0 else 128-code
def test():
    with tempfile.TemporaryDirectory() as d:
        env={**os.environ,"LIGHT_TURNS":d+"/t","LIGHT_WIDTH":"2","LIGHT_FREE":d+"/much"};open(d+"/much","w").write("40000");env.pop("LIGHT_TURN",None);me=[sys.executable,"-I",os.path.abspath(__file__)];began=time.time()
        def holds():
            for n in("go","on"):
                if os.path.exists(d+"/"+n):os.unlink(d+"/"+n)
            h=[subprocess.Popen(me+["sh","-c",f"echo x >> {d}/on; while [ ! -e {d}/go ]; do sleep .05; done"],env=env,stdout=subprocess.DEVNULL) for _ in range(2)]
            while not os.path.exists(d+"/on") or len(open(d+"/on").read().split())<2:time.sleep(.05)
            return h
        def stands(p):
            while not any(n.endswith(f"-{p.pid}") for n in os.listdir(d+"/t/line")):time.sleep(.05)
        runs=[subprocess.Popen(me+["sh","-c",f"echo s >> {d}/log; sleep 2; echo e >> {d}/log"],env=env,stdout=subprocess.DEVNULL) for _ in range(3)];codes=[r.wait() for r in runs];most=now=0
        for l in open(d+"/log"):now+=1 if l[0]=="s" else -1;most=max(most,now)
        assert codes==[0,0,0] and most==2 and time.time()-began>=4,(codes,most);assert subprocess.call(me+["sh","-c","exit 7"],env=env)==7
        hold=holds();late=[]
        for size in(3,1,2):late.append(subprocess.Popen(me+["sh","-c",f"echo {size} >> {d}/order; sleep 1.5"]+["x.ts"]*size,env=env,stdout=subprocess.DEVNULL));stands(late[-1])
        open(d+"/go","w").close();[p.wait() for p in hold+late];order=open(d+"/order").read().split();assert order[2]=="3" and set(order[:2])=={"1","2"},order
        open(d+"/t/order","w").write("second-stage\nfirst-of-all # the word of today\n");hold=holds();late=[]
        for name in("small","first-of-all-stage","second-stage-x"):late.append(subprocess.Popen(me+["sh","-c",f"echo {name} >> {d}/order2; sleep 1.5",name]+["x.ts"]*(1 if name=="small" else 9),env=env,stdout=subprocess.DEVNULL));stands(late[-1])
        open(d+"/go","w").close();[p.wait() for p in hold+late];order=open(d+"/order2").read().split();assert order[2]=="small",order
        open(d+"/t/order","w").write("none\n");hold=[subprocess.Popen(me+["sh","-c",f"while [ ! -e {d}/free ]; do sleep .05; done"],env=env,stdout=subprocess.DEVNULL) for _ in range(2)];late=[]
        while sum(os.path.getsize(f"{d}/t/{n}")>=0 and subprocess.run([sys.executable,"-I","-c","import fcntl,sys;f=open(sys.argv[1]);fcntl.flock(f,fcntl.LOCK_EX|fcntl.LOCK_NB)",f"{d}/t/{n}"],stderr=subprocess.DEVNULL).returncode!=0 for n in os.listdir(d+"/t") if n.startswith("turn-"))<2:time.sleep(.05)
        for name in("aa","bb","cc"):
            late.append(subprocess.Popen(me+["sh","-c",f"echo {name} >> {d}/order3; while [ $(wc -l < {d}/order3) -lt 2 ]; do sleep .05; done",name+"-stage"]+["x.ts"]*3,env=env,stdout=subprocess.DEVNULL))
            while not any(n.endswith(f"-{late[-1].pid}") for n in os.listdir(d+"/t/line")):time.sleep(.05)
        open(d+"/t/order","w").write("cc\n")
        while not any(n.startswith("00000-1-") for n in os.listdir(d+"/t/line")):time.sleep(.05)
        time.sleep(1.5);open(d+"/free","w").close();[p.wait() for p in hold+late];order=open(d+"/order3").read().split();assert "cc" in order[:2] and order[-1]=="bb",("a new order reaches runs that wait",order)
        os.makedirs(d+"/own");[shutil.copy2(HERE+"/"+n,d+"/own/"+n) for n in("light-turn.py","sync_age.py")];own=d+"/own/light-turn.py";body=open(own).read()
        os.unlink(d+"/free");hold=[subprocess.Popen(me+["sh","-c",f"echo x >> {d}/held; while [ ! -e {d}/free ]; do sleep .05; done"],env=env,stdout=subprocess.DEVNULL) for _ in range(2)]
        while not os.path.exists(d+"/held") or len(open(d+"/held").read().split())<2:time.sleep(.05)
        waits=subprocess.Popen([sys.executable,"-I",own,"sh","-c",f"echo $LIGHT_TEXT-$LIGHT_SINCE > {d}/text"],env=env,stdout=subprocess.DEVNULL);line=lambda:[n for n in os.listdir(d+"/t/line") if n.endswith(f"-{waits.pid}")]
        while not line():time.sleep(.05)
        was=line();open(own+".n","w").write("def (");os.replace(own+".n",own);time.sleep(2.5);assert waits.poll() is None and line()==was,"a text that cannot be read is left alone"
        open(own+".n","w").write(body.replace('"LIGHT_TURN":str(i)','"LIGHT_TURN":str(i),"LIGHT_TEXT":"new"',1));os.replace(own+".n",own);time.sleep(2.5);assert line()==was,("the place stays",was,line())
        open(d+"/free","w").close();assert waits.wait(30)==0 and [p.wait() for p in hold]==[0,0] and open(d+"/text").read().strip()=="new-","a waiting run takes the new text"
        env2={**env,"LIGHT_WIDTH":"2","LIGHT_STAGE":"one"};two=[subprocess.Popen(me+["sh","-c",f"echo s >> {d}/same; sleep 1.5; echo e >> {d}/same"],env=env2,stdout=subprocess.DEVNULL) for _ in range(2)];assert [p.wait() for p in two]==[0,0] and open(d+"/same").read().split()==["s","e","s","e"]
        open(d+"/t/quiet","w").close();open(d+"/t/order","w").write("");open(d+"/room","w").write("23551");env3={**env,"LIGHT_FREE":d+"/room"};open(d+"/t/quiet-pass","w").write("named-one-stage # word\nnamed-two-stage\n")
        def go(stage,line):return subprocess.Popen(me+["sh","-c",line,"parallel-stage-test.sh",stage],env={**env3,"LIGHT_WIDTH":"2"},stdout=subprocess.PIPE,text=True)
        other=go("other-stage",f"echo other >> {d}/pass");time.sleep(.5);one=go("named-one-stage",f"echo s >> {d}/pass; sleep 1.5; echo e$LIGHT_TURN >> {d}/pass");two=go("named-two-stage",f"echo s >> {d}/pass; sleep 1.5; echo e$LIGHT_TURN >> {d}/pass");time.sleep(2.5)
        assert not os.path.exists(d+"/pass"),"too little disk, nobody starts";open(d+"/room","w").write("23552");said=one.communicate(timeout=30)[0]+two.communicate(timeout=30)[0]
        assert open(d+"/pass").read().split()==["s","e0","s","e0"] and other.poll() is None,("only the named ones, one at a time, both in turn 0",open(d+"/pass").read());assert said.count("before 23552, lowest 23552, after 23552")==2,said
        three=go("named-one-stage",f"echo go >> {d}/pass; sleep 60; echo never >> {d}/pass")
        while "go" not in open(d+"/pass").read():time.sleep(.05)
        open(d+"/room","w").write("23039");said=three.communicate(timeout=30)[0];assert "ENDED: 23039" in said and three.returncode==143 and "never" not in open(d+"/pass").read(),(said,three.returncode)
        open(d+"/room","w").write("28671");os.unlink(d+"/t/quiet");time.sleep(2.5);assert other.poll() is None,"below 28 GiB nothing ordinary starts";open(d+"/room","w").write("28672");assert other.wait(30)==0 and "other" in open(d+"/pass").read(),"without quiet the rest goes on"
    print("passes")
if __name__=="__main__":
    if sys.argv[1:]==["--test"]:test();sys.exit()
    if len(sys.argv)<2:sys.exit(__doc__)
    sys.exit(main(sys.argv[1:]))

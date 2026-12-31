#!/usr/bin/env python3
"""🎫️ types-turn.py <stage> <command>...: the one place for a type check on this machine, given in the order of `light-turns/order` (the file of the light line), then first come first served; who has waited three hours goes before all. It holds the same lock file as before (`hub-slots/types7.lock`), so nobody who still takes it with `lockf` works beside it. The lock is held by this program alone, never by what the command starts, and ends with it. Signals are handed on. | --test"""
import fcntl,os,signal,subprocess,sys,tempfile,time
H=os.path.expanduser("~/.local/share/semio/");LOCK=os.environ.get("TYPES_LOCK") or H+"hub-slots/types7.lock";ORDER=os.environ.get("TYPES_ORDER") or H+"light-turns/order";LINE=LOCK+".line/";LONGEST=3*3600
def place(stage):
    try:names=[n for n in (l.split("#")[0].strip() for l in open(ORDER,encoding="utf8")) if n]
    except OSError:return 999
    return next((i for i,n in enumerate(names) if stage.startswith(n)),999)
def rank(at,since):return (-1,since) if time.time_ns()-since>LONGEST*1e9 else (at,since)
def ahead(mine):
    n=0
    for f in os.listdir(LINE):
        if f==mine:continue
        at,since,pid=map(int,f.split("-"))
        try:os.kill(pid,0)
        except ProcessLookupError:
            try:os.unlink(LINE+f)
            except FileNotFoundError:pass
            continue
        except PermissionError:pass
        a,b,_=map(int,mine.split("-"));n+=rank(at,since)<rank(a,b)
    return n
def main(stage,command):
    os.makedirs(LINE,exist_ok=True);since=time.time_ns();mine=None;told=0;lock=open(LOCK,"a")
    def leave(n,_):raise SystemExit(128+n)
    for n in(signal.SIGTERM,signal.SIGINT,signal.SIGHUP):signal.signal(n,leave)
    try:
        while True:
            now=f"{place(stage)}-{since}-{os.getpid()}"
            if now!=mine:
                open(LINE+now,"w").close()
                if mine:os.unlink(LINE+mine)
                mine=now
            before=ahead(mine)
            if not before:
                try:fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB);break
                except BlockingIOError:pass
            if time.monotonic()-told>60 or not told:print(f"[types] waiting for the place, {before} before this one",flush=True);told=time.monotonic()
            time.sleep(.5)
    finally:
        if mine:os.unlink(LINE+mine)
    child=subprocess.Popen(command)
    for n in(signal.SIGTERM,signal.SIGINT,signal.SIGHUP):signal.signal(n,lambda s,_:child.send_signal(s))
    code=child.wait();return code if code>=0 else 128-code
def test():
    with tempfile.TemporaryDirectory() as d:
        env={**os.environ,"TYPES_LOCK":d+"/lock","TYPES_ORDER":d+"/order"};me=[sys.executable,"-I",os.path.abspath(__file__)];open(d+"/order","w").write("second\nfirst\n");open(d+"/lock","w").close();os.makedirs(d+"/lock.line")
        def until(f):
            end=time.time()+30
            while not f():assert time.time()<end;time.sleep(.05)
        read=lambda:open(d+"/log").read().split() if os.path.exists(d+"/log") else []
        hold=subprocess.Popen(["/usr/bin/lockf","-k",d+"/lock","sh","-c",f"echo held >> {d}/log; while [ ! -e {d}/free ]; do sleep .05; done"]);until(lambda:read()==["held"]);runs=[]
        for k,n in enumerate(("nobody-stage","first-stage","second-stage")):runs.append(subprocess.Popen(me+[n,"sh","-c",f"echo {n} >> {d}/log; exit {k}"],env=env,stdout=subprocess.DEVNULL));until(lambda:len(os.listdir(d+"/lock.line"))==k+1)
        gone=subprocess.Popen(me+["second-x","true"],env=env,stdout=subprocess.DEVNULL);until(lambda:len(os.listdir(d+"/lock.line"))==4);gone.kill();gone.wait();time.sleep(1.2);assert read()==["held"],"one place, also against lockf"
        open(d+"/order","w").write("first\nsecond\n");time.sleep(1.2);open(d+"/free","w").close();hold.wait();assert [r.wait(30) for r in runs]==[0,1,2],"the command's own exit";assert read()==["held","first-stage","second-stage","nobody-stage"],read()
    print("passes")
if __name__=="__main__":
    if sys.argv[1:]==["--test"]:test()
    elif len(sys.argv)<3:sys.exit(__doc__)
    else:sys.exit(main(sys.argv[1],sys.argv[2:]))

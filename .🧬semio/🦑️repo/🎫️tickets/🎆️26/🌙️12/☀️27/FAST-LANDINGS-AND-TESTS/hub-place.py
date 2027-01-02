#!/usr/bin/env python3
"""🎟️ hub-place.py: the one place on the hub for something large, over 1.5 GB or over 20,000 files read (coordinating session, 2 January 2027, 11:33: until 20:00 one at a time, for all sessions: full types, would-promote, whole plans, trials of the sync, comparisons of a Mac with live, the sieve).
  run <who> <what> <minutes> -- <command…>   waits for its turn, runs the command, gives the place back when it ends, however it ends
  hold <who> <what> <minutes> <pid>          the same for something that runs already: the place is taken until that process is gone
  list                                       who has the place, who waits, in order
  first <part of a name>                     puts a waiting one before all others
Order: `hub-place-order` in ~/.local/share/semio, one `<who> <number>` a line, lower goes first (10 when not named); then who came first. The place is a lock of the kernel, so a caller that dies frees it. <minutes> is only an announcement: who takes longer than twice of it is named in `list`, nobody is ended. Exit: the command's own; 75 when it waited six hours.
@see hub-calm.py"""
import fcntl,json,os,signal,subprocess,sys,time
S=os.path.expanduser(os.environ.get("HUB_PLACE_HOME") or "~/.local/share/semio/");Q=S+"hub-place-queue/";LOCK=S+"hub-place.lock";NOW=S+"hub-place-now.json";ORDER=S+"hub-place-order"
def alive(p):
    try:os.kill(p,0);return True
    except ProcessLookupError:return False
    except PermissionError:return True
def rank(who):
    try:return next((int(l.split()[1]) for l in open(ORDER,encoding="utf8") if l.split()[:1]==[who]),10)
    except(OSError,ValueError,IndexError):return 10
def waiting():
    """🚶️ Who waits, in order; entries of dead callers are taken away."""
    out=[]
    for n in os.listdir(Q) if os.path.isdir(Q) else []:
        try:d=json.load(open(Q+n,encoding="utf8"))
        except(OSError,ValueError):continue
        if alive(d["pid"]):out.append({**d,"file":n})
        else:
            try:os.remove(Q+n)
            except OSError:pass
    return sorted(out,key=lambda d:(not d.get("first"),rank(d["who"]),d["at"]))
def write(f,d):
    open(f+".n","w",encoding="utf8").write(json.dumps(d,ensure_ascii=False));os.replace(f+".n",f)
def take(who,what,minutes,pid,limit=21600,rest=3):
    """🔒️ Waits until this caller is the first and the lock is free; gives the open lock, or None after the limit."""
    os.makedirs(Q,exist_ok=True);me=Q+f"{time.time_ns()}-{os.getpid()}.json";write(me,{"who":who,"what":what,"minutes":minutes,"pid":os.getpid(),"at":time.time()});end=time.time()+limit;said=None
    f=open(LOCK,"a+")
    try:
        while time.time()<end:
            w=waiting();place=next((i for i,d in enumerate(w) if d["pid"]==os.getpid()),0)
            if place==0:
                try:fcntl.flock(f,fcntl.LOCK_EX|fcntl.LOCK_NB);write(NOW,{"who":who,"what":what,"minutes":minutes,"pid":pid or os.getpid(),"since":time.time()});return f
                except BlockingIOError:pass
            if said!=place:said=place;print(time.strftime("%T"),f"waits for the hub's place, {place} before it; now: {now()}",file=sys.stderr,flush=True)
            time.sleep(rest)
        f.close();return None
    finally:
        try:os.remove(me)
        except OSError:pass
def now():
    """👀️ Who has the place, by the lock itself and not by the note alone."""
    with open(LOCK,"a+") as f:
        try:fcntl.flock(f,fcntl.LOCK_EX|fcntl.LOCK_NB);return "free"
        except BlockingIOError:pass
    try:d=json.load(open(NOW,encoding="utf8"));m=(time.time()-d["since"])/60;return f"{d['who']}: {d['what']}, for {m:.0f} of {d['minutes']} minutes"+(" | MUCH LONGER THAN SAID" if m>2*d["minutes"] else "")
    except(OSError,ValueError,KeyError):return "taken, by whom is not written"
def run(who,what,minutes,command):
    f=take(who,what,minutes,None)
    if f is None:print("no place in six hours");return 75
    p=subprocess.Popen(command)
    for s in(signal.SIGTERM,signal.SIGINT,signal.SIGHUP):signal.signal(s,lambda n,_:p.send_signal(n))
    while True:
        try:return p.wait()
        except InterruptedError:pass
def hold(who,what,minutes,pid):
    f=take(who,what,minutes,pid)
    while f and alive(pid):time.sleep(3)
    return 0 if f else 75
def test():
    import tempfile
    d=tempfile.mkdtemp()+"/";env={**os.environ,"HUB_PLACE_HOME":d};open(d+"hub-place-order","w").write("b 1\n");me=[sys.executable,"-I",os.path.abspath(__file__)];log=d+"log";say=lambda x,t:["/bin/sh","-c",f"echo {x} >> {log}; sleep {t}"];go=lambda w,c:subprocess.Popen([*me,"run",w,"x","1","--",*c],env=env,stderr=subprocess.DEVNULL)
    a=go("a",say("a",4));time.sleep(1.2);c=go("c",say("c",.1));time.sleep(.6);b=go("b",say("b",.1));l=lambda:subprocess.run([*me,"list"],env=env,capture_output=True,text=True).stdout;time.sleep(.8);t=l();assert "a: x" in t and t.index(" b ")<t.index(" c "),t
    assert [p.wait() for p in(a,b,c)]==[0,0,0] and open(log).read().split()==["a","b","c"] and "free" in l();e=go("e",["/bin/sh","-c","exit 7"]);assert e.wait()==7
    k=go("k",["/bin/sleep","60"]);time.sleep(1);k.terminate();k.wait();assert "free" in l(),l();print("all good")
def main(a):
    if a==["test"]:return test()
    if a[:1]==["run"] and "--" in a:i=a.index("--");return run(a[1],a[2],float(a[3]),a[i+1:])
    if a[:1]==["hold"]:return hold(a[1],a[2],float(a[3]),int(a[4]))
    if a[:1]==["first"]:
        for d in waiting():
            if a[1] in d["who"]+" "+d["what"]:f=Q+d.pop("file");write(f,{**d,"first":True});print("goes first:",d["who"],d["what"]);return 0
        print("nobody waits by that name");return 1
    if a==["list"]:
        print("the place:",now())
        for i,d in enumerate(waiting(),1):print(f"  {i}. {d['who']} | {d['what']} | about {d['minutes']:.0f} minutes | waits since {time.strftime('%T',time.localtime(d['at']))}")
        return 0
    print(__doc__);return 2
if __name__=="__main__":sys.exit(main(sys.argv[1:]))

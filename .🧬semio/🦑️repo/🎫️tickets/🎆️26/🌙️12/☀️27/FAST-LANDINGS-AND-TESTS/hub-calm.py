#!/usr/bin/env python3
"""🌡️ hub-calm.py [wait [minutes] | run <command>...] | --test: may something heavy of our own begin on the hub now? By day yes (exit 0) while the load over five minutes is not above the figure in `~/.local/share/semio/hub-load-limit` (24 when it is missing). From 23:30 to 06:30 up to 35, when nothing else heavy of ours runs and g1-m15, m18 and m21 each have fewer than 200 changes waiting; otherwise the figure of the day. `wait` asks every 20 s until it is so, at most the minutes named (600), then exit 1. `run` waits likewise and holds the one place of the night while the command runs; meant for what `ours` does not know by name. What runs already may end (coordinating session, 31 December, 21:50 and 21:55: the slow Macs publish in 65 to 83 s in the quiet, in 136 to 153 s at a load of 35). `SEMIO_HUB_URGENT=<whose word>` passes and says so; only by the word of the coordinating session."""
import fcntl,json,os,re,subprocess,sys,time
S=os.path.expanduser("~/.local/share/semio/");R="/Users/Shared/semio-store/v1/origins/";SLOW=("g1-m15","g1-m18","g1-m21");NIGHT=35.0;PLACE=S+"hub-heavy.lock"
OURS=re.compile(r"/(parallel-stage-test\.sh|stage-types-7\.sh|would-promote[\w.-]*\.py) ")
def limit(path=S+"hub-load-limit"):
    try:return float(open(path,encoding="utf8").read().split()[0])
    except (OSError,ValueError,IndexError):return 24.0
def night(now=None):
    """🌙️ From 23:30 to 06:30."""
    t=time.localtime(now);m=60*t.tm_hour+t.tm_min;return m>=1410 or m<390
def waiting(root=R):
    """📮️ The most changes that wait on one of the slow machines by its own record; without a fresh record it counts as too many."""
    most=0
    for m in SLOW:
        try:d=json.load(open(f"{root}{m}/attest.json",encoding="utf8"));most=max(most,d["queue"]["incoming"] if time.time()-d["wallMs"]/1000<900 else 10**6)
        except (OSError,ValueError,KeyError,TypeError):return 10**6
    return most
def ours():
    """🏋️ Whether something heavy of ours runs: by name, or because `run` holds the place."""
    if OURS.search(subprocess.run(["ps","-axww","-o","command="],capture_output=True,text=True,errors="replace").stdout.replace("\n"," \n")):return True
    with open(PLACE,"a") as f:
        try:fcntl.flock(f,fcntl.LOCK_EX|fcntl.LOCK_NB);return False
        except BlockingIOError:return True
def calm(load=None,top=None,dark=None,most=None,busy=None):
    load=os.getloadavg()[1] if load is None else load
    if load<=(limit() if top is None else top) and not (night() if dark is None else dark):return True
    if not (night() if dark is None else dark):return False
    if busy() if callable(busy) else ours() if busy is None else busy:return False
    return load<=(limit() if top is None else top) or load<=NIGHT and (waiting() if most is None else most)<200
def test():
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        open(d+"/a","w").write("30 # word\n");open(d+"/b","w").write("much");assert limit(d+"/a")==30 and limit(d+"/b")==24 and limit(d+"/none")==24;assert waiting(d+"/")>200,"no record is no calm"
    at=lambda h,m:time.mktime((2027,1,1,h,m,0,0,0,-1));assert [night(at(*x)) for x in((23,29),(23,30),(0,0),(6,29),(6,30),(12,0))]==[False,True,True,True,False,False]
    for a,w in (((24,24,False,0,True),True),((24.1,24,False,0,False),False),((35,24,True,199,False),True),((35.1,24,True,0,False),False),((30,24,True,200,False),False),((20,24,True,900,False),True),((20,24,True,0,True),False)):assert calm(*a)==w,a
    assert OURS.search("/bin/zsh /x/stage-types-7.sh a-stage ") and not OURS.search("sed -n 1p notes-would-promote.txt ");print("passes")
def wait(minutes):
    end=time.time()+60*minutes;told=False
    while not calm():
        if time.time()>end:return False
        if not told:print(f"[calm] {time.strftime('%T')} waits, the load over five minutes is {os.getloadavg()[1]:.0f}",flush=True);told=True
        time.sleep(20)
    if told:print(f"[calm] {time.strftime('%T')} goes on",flush=True)
    return True
def main(a):
    if a==["--test"]:return test()
    who=os.environ.get("SEMIO_HUB_URGENT")
    if who:print(f"[calm] passes although the load is {os.getloadavg()[1]:.0f}: {who}",flush=True)
    if a[:1]==["run"]:
        if not who and not wait(600):return 1
        with open(PLACE,"a") as f:
            if not who:fcntl.flock(f,fcntl.LOCK_EX)
            return subprocess.run(a[1:]).returncode
    return 0 if who or (wait(float(a[1]) if len(a)>1 else 600) if a[:1]==["wait"] else calm()) else 1
if __name__=="__main__":sys.exit(main(sys.argv[1:]))

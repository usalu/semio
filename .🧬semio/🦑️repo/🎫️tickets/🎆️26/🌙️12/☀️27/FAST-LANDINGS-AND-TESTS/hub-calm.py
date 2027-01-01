#!/usr/bin/env python3
"""🌡️ hub-calm.py [wait [minutes] | run <command>...] | --test: may something heavy of our own begin on the hub now? By day yes (exit 0) while nothing heavy of ours runs and the running small Macs wait less than 300 ms for the shared store, the median of their last ten minutes by the book each keeps itself (coordinating session, 1 January 2027, 09:08: that is what people feel; each test or build on the hub made it two to three times longer). From 07:00 to 19:00 that holds only for what is urgent (`SEMIO_HUB_URGENT=<whose word and why>`); everything else begins below 250 ms (coordinating session, 1 January 2027, 12:12: the slow Macs' rounds get longer with the store's answer time). `SEMIO_HUB_ANY_LOAD=<whose word and why>` asks no figure at all and is for the day guard's one look and a landing that opens something shut. Between 300 and 450 nothing new begins; `over` says yes (exit 0) when it has been above 450 for a quarter of an hour: then what runs pauses or ends; so it does when the hub has moved more than 20,000 pages a second in and out of compressed memory in each of five minutes running (lean-builds, 1 January 2027: 100,000 during the whole graph read, 77 to 1,300 in quiet). `over` has to be asked about once a minute for that, since it keeps the counters itself. `store` prints the figures. Only when fewer than four of them can be read the older rule holds: the load over five minutes not above the figure in `~/.local/share/semio/hub-load-limit` (24 when it is missing). From 23:30 to 06:30 (for one day later by `hub-night-until`) whatever load and processor say, one heavy thing of ours at a time, while g1-m15, m18 and m21 each have fewer than 200 files of the working tree waiting (git's objects not counted) and need at most 120 s to publish in the median of their last three rounds (`slow-rounds.py` keeps them): that measures what is to be protected instead of guessing it from the hub. `wait` asks every 20 s until it is so, at most the minutes named (600), then exit 1. `run` waits likewise and holds the one place of the night while the command runs; meant for what `ours` does not know by name. What runs already may end (coordinating session, 31 December, 21:50 to 22:50: the slow Macs publish in 65 to 83 s in the quiet, in 136 to 153 s at a load of 35). `SEMIO_HUB_URGENT=<whose word>` passes and says so; only by the word of the coordinating session."""
import fcntl,json,os,re,subprocess,sys,time
S=os.path.expanduser("~/.local/share/semio/");R="/Users/Shared/semio-store/v1/origins/";SLOW=("g1-m15","g1-m18","g1-m21");LONGEST=120;PLACE=S+"hub-heavy.lock"
OURS=re.compile(r"/(parallel-stage-test\.sh|stage-types-7\.sh|would-promote[\w.-]*\.py|whole-read\.py) ")
def limit(path=S+"hub-load-limit"):
    try:return float(open(path,encoding="utf8").read().split()[0])
    except (OSError,ValueError,IndexError):return 24.0
def dawn(now=None,path=S+"hub-night-until"):
    """🌅️ The minute the night ends: 06:30, or for one day the time in `hub-night-until` (`2027-01-01 07:00 # whose word`), never later than 08:00; a line of another day counts for nothing."""
    try:d,h=open(path,encoding="utf8").read().split()[:2];a,b=map(int,h.split(":"));return min(480,60*a+b) if d==time.strftime("%Y-%m-%d",time.localtime(now)) else 390
    except (OSError,ValueError):return 390
def night(now=None,path=S+"hub-night-until"):
    """🌙️ From 23:30 to dawn."""
    t=time.localtime(now);m=60*t.tm_hour+t.tm_min;return m>=1410 or m<dawn(now,path)
def waiting(root=R):
    """📮️ The most files of the working tree that wait on one of the slow machines by its own record; without a fresh record it counts as too many."""
    most=0
    for m in SLOW:
        try:d=json.load(open(f"{root}{m}/attest.json",encoding="utf8"));most=max(most,d["queue"]["checkout"] if time.time()-d["wallMs"]/1000<900 else 10**6)
        except (OSError,ValueError,KeyError,TypeError):return 10**6
    return most
def slowest(path=S+"slow-rounds.json",now=None):
    """🐢️ The longest publish among the slow machines, each the median of its last three rounds, in seconds; without three rounds or a fresh record it counts as too long."""
    try:d=json.load(open(path,encoding="utf8"));return max(sorted(r["publish"] for r in d["rounds"][m][-3:])[1] if len(d["rounds"][m])>2 else 10**6 for m in SLOW) if (now or time.time())-d["at"]<180 else 10**6
    except (OSError,ValueError,KeyError,IndexError,TypeError):return 10**6
def ours():
    """🏋️ Whether something heavy of ours runs: by name, because `run` holds the place, or because another session has asked for the next turn (`light-turns/another-heavy-turn`)."""
    if os.path.exists(S+"light-turns/another-heavy-turn"):return True
    if OURS.search(subprocess.run(["ps","-axww","-o","command="],capture_output=True,text=True,errors="replace").stdout.replace("\n"," \n")):return True
    with open(PLACE,"a") as f:
        try:fcntl.flock(f,fcntl.LOCK_EX|fcntl.LOCK_NB);return False
        except BlockingIOError:return True
def rests(path=S+"hub-rest",now=None):
    """🛑️ By day nothing heavy of ours begins while this file holds, whatever the load says: something more important has the hub. Its first line: `2027-01-01 11:00 # what, by whose word`, the end first; after it, and without an end that can be read, it holds nothing, so nobody is blocked by a file that was forgotten. Whoever extends it writes why; whoever wrote it takes it away earlier."""
    try:d,h=open(path,encoding="utf8").read().split()[:2];return (now or time.time())<time.mktime(time.strptime(d+" "+h,"%Y-%m-%d %H:%M"))
    except (OSError,ValueError):return False
SMALL=("g1-m07","g1-m10","g1-m14","g1-m15","g1-m16","g1-m18","g1-m21");BEGIN,STOP,DAY=300,450,250
def middle(v):
    v=sorted(v);return v[len(v)//2] if len(v)%2 else (v[len(v)//2-1]+v[len(v)//2])/2
def book(mac,minutes,now=None):
    """📖️ The milliseconds a Mac waited for the store, one value for each ten seconds of the last minutes, from its own book."""
    import importlib.util
    s=importlib.util.spec_from_file_location("ring_history",os.path.dirname(os.path.abspath(__file__))+"/ring-history.py");m=importlib.util.module_from_spec(s);s.loader.exec_module(m);now=now or time.time()
    return [(at,v[0]) for at,v in m.rows(mac,["metrics.self.publish.duration"],now-60*minutes)[1] if v[0] is not None]
def store(minutes=10,read=book,macs=SMALL):
    """🛒️ The median over the small Macs of each one's own median; None when fewer than four have a fresh book."""
    each={}
    for m in macs:
        try:v=[x for _,x in read(m,minutes)]
        except Exception:continue
        if len(v)>=minutes:each[m]=middle(v)
    return (middle(list(each.values())),each) if len(each)>=4 else (None,each)
def over(read=book,now=None):
    """🧯️ Above the upper figure in each of the last three spans of five minutes: what runs of ours pauses or ends."""
    now=now or time.time();spans=[]
    for k in(0,1,2):
        q,_=store(5,lambda m,_:[(a,x) for a,x in read(m,15) if now-300*(k+1)<=a<now-300*k]);spans.append(q)
    return all(q is not None and q>STOP for q in spans)
PAGES=20000
def pages():
    """🧠️ Pages compressed and decompressed since the start of the machine."""
    rows=dict(l.split(":",1) for l in subprocess.run(["vm_stat"],capture_output=True,text=True,check=True).stdout.splitlines()[1:] if ":" in l);return sum(int(rows[k].strip().rstrip(".")) for k in("Compressions","Decompressions"))
def squeezed(path=S+"hub-pages.json",now=None,count=pages):
    """🗜️ Notes the counter and says whether every step of the last five minutes was above PAGES. Too few looks, a gap of more than two minutes or a counter that began anew is no yes."""
    now=now or time.time()
    try:seen=[x for x in json.load(open(path,encoding="utf8")) if 0<=now-x[0]<=420]
    except (OSError,ValueError,TypeError,IndexError):seen=[]
    try:seen.append([now,count()])
    except (OSError,ValueError,KeyError,subprocess.SubprocessError):return False
    with open(path+f".{os.getpid()}","w",encoding="utf8") as f:json.dump(seen,f)
    os.replace(path+f".{os.getpid()}",path);last=[x for x in seen if now-x[0]<=330];steps=[(b[0]-a[0],b[1]-a[1]) for a,b in zip(last,last[1:]) if b[0]-a[0]>=1]
    return bool(steps) and last[-1][0]-last[0][0]>=285 and all(t<=120 and n>PAGES*t for t,n in steps)
def line(now=None,urgent=None):
    """📐️ The figure below which something may begin now."""
    h=time.localtime(now).tm_hour;return BEGIN if (bool(os.environ.get("SEMIO_HUB_URGENT")) if urgent is None else urgent) or not 7<=h<19 else DAY
def calm(load=None,top=None,dark=None,most=None,busy=None,rounds=None,rest=None,shop=False):
    load=os.getloadavg()[1] if load is None else load
    if not (night() if dark is None else dark) and (rests() if rest is None else rest):return False
    if not (night() if dark is None else dark):
        q=store()[0] if shop is False and top is None else None if shop is False else shop
        if q is not None:return q<(line() if shop is False else BEGIN) and not (busy() if callable(busy) else ours() if busy is None else busy)
        return load<=(limit() if top is None else top)
    if busy() if callable(busy) else ours() if busy is None else busy:return False
    return (waiting() if most is None else most)<200 and (slowest() if rounds is None else rounds)<=LONGEST
def test():
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        open(d+"/a","w").write("30 # word\n");open(d+"/b","w").write("much");assert limit(d+"/a")==30 and limit(d+"/b")==24 and limit(d+"/none")==24;assert waiting(d+"/")>200,"no record is no calm"
    at=lambda h,m:time.mktime((2027,1,1,h,m,0,0,0,-1));assert [night(at(*x),"/none") for x in((23,29),(23,30),(0,0),(6,29),(6,30),(12,0))]==[False,True,True,True,False,False]
    with tempfile.TemporaryDirectory() as d:
        f=d+"/n";w=lambda s:open(f,"w").write(s);w("2027-01-01 07:00 # word\n");assert [night(at(*x),f) for x in((6,45),(7,0),(12,0))]==[True,False,False];w("2026-12-31 07:00");assert not night(at(6,45),f),"yesterday's word";w("2027-01-01 23:00");assert not night(at(8,1),f);w("soon");assert not night(at(6,31),f)
    for a,w in (((24,24,False,0,True),True),((24.1,24,False,0,False),False),((50,24,True,199,False,120),True),((50,24,True,0,False,120.1),False),((30,24,True,200,False,10),False),((50,24,False,0,False,10),False),((20,24,True,900,False,10),False),((20,24,True,0,True),False)):assert calm(*a,**({} if len(a)>6 else {"rest":False}))==w,a
    assert not calm(1,24,False,0,False,10,True) and calm(50,24,True,0,False,10,True),"the rest holds by day, the night has its own rule"
    with tempfile.TemporaryDirectory() as d:
        f=d+"/r";w=lambda s:open(f,"w").write(s);w("2027-01-01 11:00 # the graph\n");assert rests(f,at(10,59)) and not rests(f,at(11,0));w("the graph, no end");assert not rests(f,at(9,0)) and not rests(d+"/none",at(9,0))
    assert [calm(99,24,False,0,b,10,False,q) for q,b in((299,False),(300,False),(299,True),(460,False))]==[True,False,False,False] and calm(20,24,False,0,False,10,False,None) and not calm(30,24,False,0,False,10,False,None) and calm(50,24,True,0,False,10,True,900),"by day the store decides, the load only without it, the night has its own rule"
    assert [line(at(h,0),u) for h,u in((6,False),(7,False),(12,False),(12,True),(18,False),(19,False))]==[300,250,250,300,250,300]
    say=lambda **k:(lambda m,n:[(1000-i*10,k.get(m[3:],200)) for i in range(n*6)]);assert store(10,say(m15=900))[0]==200 and store(10,say(),SMALL[:3])[0] is None and middle([1,9,2])==2 and middle([1,2,3,9])==2.5
    high=lambda f:(lambda m,n:[(1000-i*10-1,f(i*10)) for i in range(90)]);assert over(high(lambda a:500),1000) and not over(high(lambda a:500 if a<700 else 100),1000) and not over(high(lambda a:440),1000)
    def looks(rows):
        with tempfile.TemporaryDirectory() as d:return [squeezed(d+"/p",1000+a,lambda:n) for a,n in rows][-1]
    fast=[(60*i,60*i*30000) for i in range(6)];assert looks(fast) and not looks(fast[:5]) and not looks([(a,n//3) for a,n in fast]) and not looks(fast[:3]+[(a,n-1500000) for a,n in fast[3:]]) and not looks([fast[0],fast[1],fast[4],fast[5]]) and not looks(fast[:5]+[(300,0)])
    with tempfile.TemporaryDirectory() as d:
        def g(at,**k):
            with open(d+"/r","w") as f:json.dump({"at":at,"rounds":{m:[{"publish":x} for x in k.get(m[3:],[50,60,70])] for m in SLOW}},f)
            return slowest(d+"/r",1000)
        assert g(990,m18=[500,80,130,90])==90 and g(990,m21=[80,90])>LONGEST and g(700)>LONGEST and slowest(d+"/none")>LONGEST
    assert OURS.search("/bin/zsh /x/stage-types-7.sh a-stage ") and OURS.search("Python -I /x/whole-read.py run ") and not OURS.search("sed -n 1p notes-would-promote.txt ");print("passes")
def wait(minutes):
    end=time.time()+60*minutes;told=False
    while not calm():
        if time.time()>end:return False
        if not told:q=store()[0];print(f"[calm] {time.strftime('%T')} waits, the small Macs wait {q:.0f} ms for the store, the load is {os.getloadavg()[1]:.0f}" if q is not None else f"[calm] {time.strftime('%T')} waits, the load over five minutes is {os.getloadavg()[1]:.0f}",flush=True);told=True
        time.sleep(20)
    if told:print(f"[calm] {time.strftime('%T')} goes on",flush=True)
    return True
def main(a):
    if a==["--test"]:return test()
    if a==["store"]:q,e=store();print(time.strftime("%T"),"median","not known" if q is None else f"{q:.0f} ms |"," ".join(f"{m[3:]} {v:.0f}" for m,v in sorted(e.items())),"| new heavy work:","may begin" if calm() else "waits","| what runs:","PAUSES" if over() else "goes on");return 0
    if a==["over"]:tight=squeezed();print("the hub only makes room in memory, more than 20,000 pages a second for five minutes") if tight else None;return 0 if over() or tight else 1
    who=os.environ.get("SEMIO_HUB_ANY_LOAD");why=os.environ.get("SEMIO_HUB_URGENT")
    if who:print(f"[calm] passes although the load is {os.getloadavg()[1]:.0f}: {who}",flush=True)
    elif why:print(f"[calm] urgent, below {line()} ms: {why}",flush=True)
    if a[:1]==["run"]:
        if not who and not wait(600):return 1
        with open(PLACE,"a") as f:
            if not who:fcntl.flock(f,fcntl.LOCK_EX)
            return subprocess.run(a[1:]).returncode
    return 0 if who or (wait(float(a[1]) if len(a)>1 else 600) if a[:1]==["wait"] else calm()) else 1
if __name__=="__main__":sys.exit(main(sys.argv[1:]))

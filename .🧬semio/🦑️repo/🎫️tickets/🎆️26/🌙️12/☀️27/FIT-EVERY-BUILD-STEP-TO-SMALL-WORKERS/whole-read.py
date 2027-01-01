"""🕸️ One whole graph read on the hub, asked for by hand: waits until the named stage is live or the time given has come, starts `repo show projects` as the graph service starts a requested read (its environment, from `🔭️read/🟦️.ts`) at normal priority with THREE helpers (`SEMIO_GRAPH_WORKERS=3`; eight of them at niceness 19 held 8.6 GB on 1 January and choked the hub), but WITHOUT publishing a work list (`SEMIO_OWNER_POOL=off`). Writes one line every 15 minutes to whole-read-progress-2027-01-01.md. Stops the read by SIGINT, as the service does (the stored records stay), when it asks for only one helper, when the pace after 30 minutes of the owners' part says more than five hours, when, after 07:00, one of g1-m15, m18 and m21 needed more than 400 s in three finished rounds (`slow-rounds.py` keeps them) or has more than 300 files waiting, when `hub-calm.py over` says that the small Macs have waited more than 450 ms for the shared store for a quarter of an hour (1 January, 09:08), when the hub compresses and decompresses more than 20,000 memory pages a second in each of five minutes running (`memory-sign.py`: 100,000 during the read of that morning, 1,200 after it, 77 to 9,800 in quiet), or when the file whole-read.stop appears beside this script. usage, from the checkout root: python3 -I whole-read.py <stage that should be live first> <HHMM latest start> | attach <pid> (watches a read that runs already, with the same stop rules)"""
import importlib.util,json,os,re,signal,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));R=os.getcwd();attach=sys.argv[1]=="attach";stage,latest=sys.argv[1],0 if attach else int(sys.argv[2]);page=T+"/whole-read-progress-2027-01-01.md";G=T+"/🗑️generated";os.makedirs(G,exist_ok=True);log=G+"/whole-read.log";stopfile=T+"/whole-read.stop"
say=lambda text:(print(time.strftime("%H:%M:%S"),text,flush=True),open(page,"a",encoding="utf8").write("- "+time.strftime("%H:%M")+" "+text+"\n"))
def live():
    s=os.path.expanduser("~/.local/share/semio/"+stage)
    return all(os.path.exists(p) and open(p,"rb").read()==open(s+"/tree/"+p,"rb").read() for p in json.load(open(s+"/stage.json"))["bases"])
if not os.path.exists(page):open(page,"w",encoding="utf8").write("# The whole graph read on the hub, 1 January 2027\n\nOne line every 15 minutes. Stop: create the file `whole-read.stop` beside this page.\n\n")
class Attached:
    """🔗️ A running read this program did not start: the same three calls as a child, told by its start time."""
    def __init__(s,pid):s.pid=pid;s.born=s.start();assert s.born,"no such process"
    def start(s):return subprocess.run(["ps","-o","lstart=","-p",str(s.pid)],capture_output=True,text=True).stdout.strip()
    def poll(s):return None if s.start()==s.born else "not known (attached)"
    def send_signal(s,n):
        if s.poll() is None:os.kill(s.pid,n)
    def wait(s,limit):
        end=time.time()+limit
        while s.poll() is None:
            if time.time()>end:raise subprocess.TimeoutExpired("read",limit)
            time.sleep(1)
while not attach and int(time.strftime("%H%M"))<latest and not live():
    if os.path.exists(stopfile):sys.exit("stopped before the start")
    time.sleep(15)
if not attach:say("stage live, waiting 150 s for the pools" if live() else "stage not live, starting at the latest time");time.sleep(0 if attach or not live() else 150)
env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off","SEMIO_BUILD_GRAPH_POLICY":"fresh","SEMIO_GRAPH_FLEET_READ":"off","SEMIO_GRAPH_BACKGROUND":"1","SEMIO_LEASE_PRIORITY":"interactive","SEMIO_GRAPH_WAVE_ROWS":"1","SEMIO_OWNER_POOL":"off","SEMIO_GRAPH_WORKERS":"3"}
if attach:
    run=Attached(int(sys.argv[2]));began=time.mktime(time.strptime(run.born));say(f"watching the running read, pid {run.pid}, started {time.strftime('%H:%M',time.localtime(began))}")
else:
    out=open(log,"w");run=subprocess.Popen(["repo","show","projects"],cwd=R,env=env,stdin=subprocess.DEVNULL,stdout=open(G+"/whole-read.out","w"),stderr=out,start_new_session=True);began=time.time();say(f"started, pid {run.pid}")
def halt(why):
    say("STOPPING: "+why);run.send_signal(signal.SIGINT)
    try:run.wait(60)
    except subprocess.TimeoutExpired:say("still running 60 s after the interrupt; look at it by hand, pid "+str(run.pid))
def helpers_of(t):
    """👷️ Busy, idle and starting helpers of ALL groups in the last line that names them: until 1 January this page showed only the first group."""
    lines=re.findall(r"\[(children busy [^\]]*)\]",t)[-1:]
    return[tuple(sum(int(g[i]) for g in re.findall(r"children busy (\d+), idle (\d+), starting (\d+)",lines[0])) for i in range(3))] if lines else []
def choking(now):
    """🧠️ True when each of the last five whole minutes needed more than 20,000 compressed and decompressed pages a second."""
    marks.append((now,sign.pages()));old=[m for m in marks if now-m[0]>=60]
    if not old:return False
    if now-old[-1][0]>=60:minutes.append((marks[-1][1]-old[-1][1])/(now-old[-1][0]));marks.clear();marks.append((now,sign.pages()))
    return len(minutes)>=5 and min(minutes[-5:])>20000
marks=[];minutes=[]
def facts():
    t=open(log,errors="replace").read();o=re.findall(r"owners (\d+) of (\d+) done: (\d+) present, (\d+) fetched from the fleet, (\d+) inferred here \((\d+) running\)",t);w=re.findall(r"asking the host for up to (\d+) worker",t);return(tuple(map(int,o[-1])) if o else None),(int(w[-1]) if w else None),helpers_of(t)
spec=importlib.util.spec_from_file_location("hub_calm",T+"/../FAST-LANDINGS-AND-TESTS/hub-calm.py");calm=importlib.util.module_from_spec(spec);spec.loader.exec_module(calm)
def slow():
    """🐢️ Why a person's Mac is held up now, or None: three finished rounds above 400 s since 07:00, or more than 300 files waiting."""
    try:book=json.load(open(os.path.expanduser("~/.local/share/semio/slow-rounds.json")))["rounds"]
    except (OSError,ValueError,KeyError):book={}
    for m in calm.SLOW:
        seen=[r["publish"] for r in book.get(m,[])]
        if m not in known:known[m]=seen;fresh[m]=[]
        elif seen and seen!=known[m]:
            fresh[m].append(seen[-1]);known[m]=seen
        if len(fresh[m])>=3 and min(fresh[m][-3:])>400:return f"{m} needed more than 400 s in three rounds"
    if calm.over():return "the small Macs have waited more than 450 ms for the shared store for a quarter of an hour"
    n=calm.waiting()
    return f"{n} files wait on one of the slow Macs" if 300<n<10**6 else None
known={};fresh={};spec=importlib.util.spec_from_file_location("memory_sign",T+"/memory-sign.py");sign=importlib.util.module_from_spec(spec);spec.loader.exec_module(sign)
first=None;told=0;helpers=None;looked=0
while run.poll() is None:
    time.sleep(10);now=time.time();o,w,c=facts()
    if os.path.exists(stopfile):halt("asked by file");break
    if choking(now):halt(f"the hub compressed and decompressed more than 20,000 memory pages a second for five minutes, last {minutes[-1]:.0f}");break
    if w is not None and helpers is None:
        helpers=w;say(f"asks the host for up to {w} helpers, {(now-began)/60:.0f} min after the start")
        if w<2:halt("only one helper, the condition is not met");break
    if o and first is None and o[0]>0:
        first=(now,o[0]);kept=G+"/whole-read-first.json"
        if attach and os.path.exists(kept) and json.load(open(kept))[0]==run.pid:first=tuple(json.load(open(kept))[1])
        else:json.dump([run.pid,first],open(kept,"w"))
    if now-told>=900 and o and first:
        told=now;pace=(o[0]-first[1])/max(1,(now-first[0])/60);left=(o[1]-o[0])/pace/60 if pace>0 else 99;say(f"{o[0]} of {o[1]} (present {o[2]}, fetched {o[3]}, made here {o[4]}, running {o[5]}); helpers busy/idle/starting {c[0] if c else '?'}; {pace:.0f} a minute, {left:.1f} h left"+(f"; memory {minutes[-1]:.0f} pages a second" if minutes else ""))
        if now-first[0]>1800 and left>5:halt(f"the pace says {left:.1f} hours");break
    if int(time.strftime("%H%M"))>=700 and now-looked>=15:
        looked=now;why=slow()
        if why:halt(why);break
say(f"ended, exit {run.poll()}, after {(time.time()-began)/60:.0f} min; last {facts()[0]}")

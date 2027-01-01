#!/usr/bin/env python3
"""🧷️ The sealed copy of the new sync program in the store, for the half hour around the change of the first Mac. ONLY on the coordinating session's word "now" with the sum.

copy-in-the-store.py lay <program> <sum> --word=<the sum once more> | watch <sum> <first Mac> [minutes] | guard <the same as watch> --log=<file> | away <sum> [--alarm] | look <sum>     [--store=<store>, for a trial]
lay: writes `v1/bootstrap/code/<sum>/` with the one file `bin/repo-darwin-aarch64`, complete before it gets its name. watch: each minute, which program every Mac names; if another than the first Mac names the sum: alarm, and the copy is taken away again and again for two hours, since the first Mac lays its own anew after ten minutes until its sync is off (exit 9). away: moves the copy out of the store's folder first, then removes it; only a folder that holds nothing but this program, also with a damaged seal; refuses while a Mac names the sum, except with --alarm. It also rings if the pin of the store names the sum: a Mac that finds NO copy lays its own ten minutes after its start and pins it. guard: the watch, detached from the session that starts it."""
import hashlib,json,os,shutil,subprocess,sys,time
A=[a for a in sys.argv[1:] if not a.startswith("--")];O=dict(a[2:].split("=",1) for a in sys.argv[1:] if a.startswith("--") and "=" in a);V=O.get("store","/Users/Shared/semio-store")+"/v1/";C=V+"bootstrap/code/"
def sum_of(p):
    h=hashlib.sha256()
    with open(p,"rb") as f:
        for b in iter(lambda:f.read(1<<20),b""):h.update(b)
    return h.hexdigest()
def sound(s):
    try:x=json.load(open(C+s+"/sealed.json"));return x["digest"]==s and len(x["files"])==1 and x["files"][0]["sha256"]==s and sum_of(C+s+"/files/bin/repo-darwin-aarch64")==s
    except (OSError,ValueError,KeyError):return False
def away(s,alarm=False):
    if not os.path.isdir(C+s):return "no copy there"
    if len(s)!=64:return "REFUSED: not a whole sum"
    inside=sorted(os.path.relpath(os.path.join(d,f),C+s) for d,_,fs in os.walk(C+s) for f in fs)
    if set(inside)-{"sealed.json","files/bin/repo-darwin-aarch64"}:return "REFUSED, THE FOLDER STAYS: it holds other files than ours"
    try:sealed=[f["sha256"] for f in json.load(open(C+s+"/sealed.json"))["files"]]
    except (OSError,ValueError,KeyError,TypeError):sealed=None
    if sealed not in (None,[s]):return "REFUSED, THE FOLDER STAYS: its seal names another program"
    who=[m for m,x in names().items() if s in x]
    if who and not alarm:return "REFUSED, THE FOLDER STAYS: "+", ".join(who)+" names this sum and needs the copy; in an alarm add --alarm"
    t=C+f".tmp-away-{os.getpid()}-{s[:12]}";os.rename(C+s,t);shutil.rmtree(t);return "gone" if sealed else "gone (its seal was damaged or missing)"
QUIET=[m for m in O.get("quiet","g1-m19,g1-m09").split(",") if m]
def report(m):
    r=[]
    for f in("attest.json","host.json","activity.json","home.json"):
        try:r.append(os.path.getmtime(V+f"origins/{m}/"+f))
        except OSError:r.append(None)
    return r
def pin():
    try:return open(V+"bootstrap/event-pins.json").read().strip()
    except OSError:return None
def names():
    r={}
    for m in sorted(os.listdir(V+"origins")):
        try:a=json.load(open(V+f"origins/{m}/attest.json"));r[m]=(a["code"],a.get("daemonDigest"),(a.get("pending") or {}).get("code"))
        except (OSError,ValueError,KeyError):pass
    return r
mode=A[0] if A else ""
if mode=="lay":
    p,s=A[1],A[2]
    if O.get("word")!=s or len(s)!=64 or sum_of(p)!=s:sys.exit("REFUSED: the word, the sum and the program do not agree")
    if os.path.exists(C+s):sys.exit("there already; sound: %s"%sound(s))
    if any(s in n for n in names().values()):sys.exit("REFUSED: a Mac names this sum already")
    t=C+f".tmp-by-hand-{os.getpid()}";os.makedirs(t+"/files/bin");f=t+"/files/bin/repo-darwin-aarch64";shutil.copyfile(p,f);os.chmod(f,0o755)
    json.dump({"version":1,"digest":s,"createdMs":int(time.time()*1000),"moduleRoot":"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree","files":[{"path":"bin/repo-darwin-aarch64","bytes":os.path.getsize(f),"sha256":s,"executable":True}]},open(t+"/sealed.json","w"));os.rename(t,C+s);print(time.strftime("%T"),"laid, sound:",sound(s))
elif mode=="watch":
    s,first=A[1],A[2];end=time.time()+60*float(A[3] if len(A)>3 else 60);seen=None;alarm=False;quiet={m:report(m) for m in QUIET};back=set();pinned=pin();print(time.strftime("%T"),"pin of the store at the beginning:",pinned,flush=True)
    while time.time()<end:
        if pin()!=pinned:
            if s in (pin() or ""):print(time.strftime("%T"),"RING: THE PIN OF THE STORE NAMES THE SUM, no Mac may fall back to older code; before it was:",pinned,"| nothing changed by me, the coordinating session decides",flush=True)
            pinned=pin()
        for m in QUIET:
            if m not in back and report(m)!=quiet[m]:back.add(m);print(time.strftime("%T"),"RING:",m,"was silent and reports now; if it has no program of its own it could take the copy: take it away unless it is known what it runs",flush=True)
        n=names();who=[m for m,x in n.items() if s in x];other=[m for m in who if m!=first]
        if other or alarm:
            if not alarm:alarm=True;end=time.time()+float(O.get("keep","7200"));print(time.strftime("%T"),"ALARM, ANOTHER MAC NAMES THE SUM:",", ".join(other),"| now: 1. the sync of",first,"OFF by its person or the coordinating session, NO RESTART of it (ten minutes after a restart without a copy it lays and pins its own); the copy is taken away now and again as often as it comes back",flush=True)
            if os.path.isdir(C+s):print(time.strftime("%T"),"the copy:",away(s,True),"| still naming it:",", ".join(who) or "nobody",flush=True)
            time.sleep(min(10,float(O.get("every","60"))));continue
        now=(tuple(who),sound(s))
        if now!=seen:print(time.strftime("%T"),f"asked {len(n)} Macs; naming it: {', '.join(who) or 'nobody'}; copy sound: {now[1]}",flush=True);seen=now
        time.sleep(float(O.get("every","60")))
    print(time.strftime("%T"),"end of the watch:","AFTER AN ALARM, two hours kept away" if alarm else "nobody else took it");sys.exit(9 if alarm else 0)
elif mode=="away":
    r=away(A[1],"--alarm" in sys.argv);print(time.strftime("%T"),r);sys.exit(3 if r.startswith("REFUSED") else 0)
elif mode=="guard":
    log=O["log"];f=open(log,"a");c=subprocess.Popen([sys.executable,"-I",os.path.abspath(__file__),"watch"]+A[1:]+[a for a in sys.argv[1:] if a.startswith("--") and not a.startswith("--log")],stdin=subprocess.DEVNULL,stdout=f,stderr=f,start_new_session=True);print(time.strftime("%T"),"watch runs by itself, pid",c.pid,"| it writes to",log)
elif mode=="look":print(time.strftime("%T"),"sound:",sound(A[1]),"| newest copies:",[(d[:8],time.strftime("%T",time.localtime(os.path.getmtime(C+d)))) for d in sorted((d for d in os.listdir(C) if not d.startswith(".")),key=lambda d:-os.path.getmtime(C+d))[:5]])
else:print(__doc__);sys.exit(2)

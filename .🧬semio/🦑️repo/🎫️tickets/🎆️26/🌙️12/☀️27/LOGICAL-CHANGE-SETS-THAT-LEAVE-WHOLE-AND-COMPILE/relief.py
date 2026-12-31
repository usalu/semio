"""🛟️ Relieves machines whose new files do not leave: when the last round of a machine took over 60 s and its last visit is 45 minutes old, waiting-files.py copies what is young (reads only) and builds whole stages of new files, waiting-tickets.py those of ticket files. One machine at a time, never a third copy on the hub, only machines that send and may be read.
By the word of the coordinating session, 31 December, 04:40:
 1. It lands ticket files by itself, new ones only: mNN-held-N-stage when vet-held.py says OK right before, at most 100 files, one per round of the slowest sender and ten minutes apart at least, by land-rule.py, never from a machine on the danger list; after a visit, and seven minutes later, follow-up.py brings the author's later edits to ticket files it brought in itself.
 On g1-m15 and g1-m03 also by day whatever the last round took, until both have fewer than 20 files waiting (coordinating session, 06:30). Stages named in relief-hold.txt wait; machines named in relief-rest.txt are neither visited nor served.
 2. Code, manifests and tools it never lands: each new stage is one row in relief-told.jsonl (stage, machine, files, crates to compile, which gap of live it closes), which the change-sets session passes on at once.
 3. Nothing lands while a sending machine has over 300 files to take in that are not git objects: unread by unread-behind.py plus `checkout` of its record (what it has read and not applied, without git objects); a number that cannot be read counts as too many. g1-m15 and g1-m03 do not hold back stages of new ticket files, and theirs go first, then those of g1-m18 (06:10), which keeps the general limit: what is brought in for the first two already lies there (coordinating session, 05:45). If what g1-m15 or g1-m03 still has before it in all is larger ten minutes after the second landing than before the first, it ends and says so.
 3a. It lands nothing while nobody watches (relief-present.txt older than 40 minutes): on 31 December it landed 112 files from 06:58 to 07:57 with the app closed.
 4. It ends when the round of a sending machine rises above 240 s, or two rounds in a row of g1-m15 above 450 s or of g1-m03 above 550 s (both are slow because of the very files that wait there); it does not start while one is above. Then relief-told.jsonl gets a row `ended`, and nobody starts it again by itself.
Every visit and landing is a line in relief.log, the rounds of all machines every ten minutes in ~/.local/share/semio/rounds.tsv.
Usage: python3 -I relief.py <hours> [--dry: builds stages, lands nothing] [--once <m18>] | --test"""
import glob,json,os,subprocess,sys,threading,time
os.environ.update(GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false")
C=os.path.dirname(os.path.abspath(__file__));L=os.path.expanduser("~/.local/share/semio/");O="/Users/Shared/semio-store/v1/origins/g1-";M=["m21","m15","m18","m03","m10","m07","m16"];LOG=C+"/relief.log";TOLD=C+"/relief-told.jsonl";DRY="--dry" in sys.argv;last={};stamp=0;landed=[os.path.getmtime(f) for f in sorted(glob.glob(L+"m[0-9][0-9]-held-*-rollback-*"),key=os.path.getmtime)[-1:]];told=set();GATE=threading.Lock();NIGHT=set(open(C+"/night-grants.txt").read().split()) if os.path.isfile(C+"/night-grants.txt") else set();RULE={};exec(open(C+"/land-rule.py",encoding="utf8").read().split('\nif "--test"')[0],RULE);R="/Users/ueli/Documents/semio/";PARENT=os.path.normpath(C+"/../../☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE")+"/";DANGER={"m02","m06","m08","m11","m17","m20","m22"}
def turn(m):
    try:o=json.load(open(O+m+"/activity.json"));return o["turnMs"]/1000 if time.time()*1000-o["wallMs"]<300_000 else None
    except(OSError,ValueError,KeyError):return None
LIMIT={"m15":(450,2),"m03":(550,2)};over={}
def high(T):
    """🧯 The machines whose newest rounds are above their limit as often in a row as it says; a round counts once, however often it is read."""
    for m,t in T.items():
        n,k=over.get(m,(0,None))
        if t and t!=k:over[m]=(n+1 if t>LIMIT.get(m,(240,1))[0] else 0,t)
    return {m:round(over[m][1]) for m in over if over[m][0]>=LIMIT.get(m,(240,1))[1]}
def test():
    c=lambda *T:(over.clear(),[high(x) for x in T][-1])[1]
    assert c({"m18":240})=={} and c({"m18":241})=={"m18":241} and c({"m18":None})=={}
    assert c({"m15":451})=={} and c({"m15":451},{"m15":451})=={} and c({"m15":451},{"m15":None},{"m15":460})=={"m15":460}
    assert c({"m15":451},{"m15":300},{"m15":460})=={} and c({"m15":440},{"m15":445})=={};assert c({"m03":551})=={} and c({"m03":551},{"m03":560})=={"m03":560} and c({"m03":360},{"m03":549})=={};assert worse({"m15":5,"m03":None},{"m15":6,"m03":9})=={"m15":(5,6)} and worse({"m15":5},{"m15":5})=={} and worse({"m15":5},{"m15":None})=={};T="| m15 | 31. 05:37 | 3.9 | 0 | 28 | 7634 |\n| m03 | none | 0 | 0 | 0 | 0 |\n| m09 | no position |";assert (rest(T,"m15"),rest(T,"m03"),rest(T,"m09"),rest(T,"m01"))==(7662,0,None,None);assert (files(T,"m15",526),files(T,"m03",0),files(T,"m15",None),files(T,"m09",5))==(554,0,None,None);real=os.path.getmtime;os.path.getmtime=lambda f:len(f)
    try:assert sorted(["/x/m21-held-1-stage/s","/x/m18-held-1-stage/s","/x/m03-held-22-stage/s","/x/m15-held-1-stage/s"],key=order)==["/x/m15-held-1-stage/s","/x/m03-held-22-stage/s","/x/m18-held-1-stage/s","/x/m21-held-1-stage/s"]
    finally:os.path.getmtime=real
    p=C+"/relief-present.txt";t=os.path.getmtime(p) if os.path.isfile(p) else None
    if t:assert watched(t+2399) and not watched(t+2401)
    print("18 cases pass" if t else "16 cases pass, relief-present.txt is not there")
def say(*a):
    with open(LOG,"a") as f:print(time.strftime("%d %H:%M"),*a,file=f)
def copies():return sum("slow-copy.py" in l or "copy-others" in l for l in subprocess.run(["ps","-A","-o","command"],capture_output=True,text=True,errors="replace").stdout.split("\n") if "python" in l.lower())
def visit(m,t):
    r=subprocess.run([sys.executable,"-B","-I",C+"/waiting-files.py",m,"720","--stages"],capture_output=True,text=True,timeout=3000);x=[l for l in r.stdout.split("\n") if "waiting NEW" in l or "STAGES" in l or "COPY FAILED" in l];y=subprocess.run([sys.executable,"-B","-I",C+"/waiting-tickets.py",m],capture_output=True,text=True,timeout=600).stdout.strip().split("\n")[-1] if r.returncode==0 else ""
    say(m,"round before",round(t),"s |"," | ".join(x)[:600],"|",y[:300])
    if r.returncode:return
    tell(m,r.stdout)
    if m in DANGER:return
    for wait in(0,420):
        time.sleep(wait)
        with GATE:
            for _ in range(80):
                if free() and watched() and not behind():break
                time.sleep(15)
            else:say(m,"follow-up waits: machines still take in",behind());continue
            f=subprocess.run([sys.executable,"-B","-I",C+"/follow-up.py",m,*([] if DRY else ["--write"])],capture_output=True,text=True,timeout=1800);a=(f.stdout+f.stderr).strip()[-400:]
            if " LIVE True " in a:landed.append(time.time())
        say(m,"follow-up:",a)
        if "NOT LANDED" in a:refused(m+" follow-up",a)
def crate(p):
    d=os.path.dirname(p)
    while d:
        for r in(L_TREE+d,R+d):
            if os.path.isfile(r+"/Cargo.toml"):
                n=[l.split('"')[1] for l in open(r+"/Cargo.toml",encoding="utf8",errors="replace") if l.startswith("name")and'"'in l];return n[0] if n else d
        d=os.path.dirname(d)
L_TREE=""
def tell(m,out):
    global L_TREE
    gaps=[l for f in("module-gaps.py.txt","manifest-gaps.py.txt","name-gaps-2.py.txt") if os.path.isfile(C+"/🗑️generated/"+f) for l in open(C+"/🗑️generated/"+f,encoding="utf8",errors="replace")]
    for n in dict.fromkeys(__import__("re").findall(rf"{m}-(?:code|asks)-\d+-stage",out)):
        f=L+n+"/stage.json"
        if not os.path.isfile(f):continue
        P=list(json.load(open(f))["bases"]);L_TREE=L+n+"/tree/";row={"at":time.strftime("%d %H:%M:%S"),"stage":n,"machine":"g1-"+m,"files":P,"crates":sorted({crate(p) or "" for p in P if p.endswith((".rs","Cargo.toml"))}-{""}),"typescript":sum(p.endswith((".ts",".tsx")) for p in P),"closes":[g.strip()[:300] for g in gaps if any(os.path.basename(p) in g and os.path.basename(os.path.dirname(p)) in g for p in P)][:10]}
        with open(TOLD,"a",encoding="utf8") as o:o.write(json.dumps(row,ensure_ascii=False)+"\n")
        say(n,"FOR THE COORDINATING SESSION, code, not landed:",len(P),"files, crates",row["crates"],"closes",len(row["closes"]),"gaps")
def refused(n,why):
    say(n,"FOR THE COORDINATING SESSION, NOT landed:",why)
    with open(TOLD,"a",encoding="utf8") as o:o.write(json.dumps({"at":time.strftime("%d %H:%M:%S"),"stage":n,"refused":why},ensure_ascii=False)+"\n")
def rest(text,m):
    """📚 What machine m still has before it in all by the table of unread-behind.py: git objects and others unread, and read but not applied; reading alone does not change it."""
    for l in text.split("\n"):
        c=[x.strip() for x in l.split("|")]
        if len(c)>7 and c[1]==m and all(x.isdigit() for x in c[4:7]):return sum(map(int,c[4:7]))
def queue(m):
    try:return rest(subprocess.run([sys.executable,C+"/../EVERY-WORKER-READY-AND-SELF-HEALING/unread-behind.py"],capture_output=True,text=True,timeout=120).stdout,m)
    except(OSError,subprocess.SubprocessError):return None
LATE=("m15","m03");start={};held=[]
def worse(s,q):return {m:(s[m],q[m]) for m in s if s[m] is not None and q.get(m) is not None and q[m]>s[m]}
def files(text,m,checkout):
    """🧮 The files that are no git objects and still lie before machine m; nothing when one of the two numbers is missing."""
    for l in text.split("\n"):
        c=[x.strip() for x in l.split("|")]
        if len(c)>7 and c[1]==m and c[5].isdigit() and isinstance(checkout,int):return int(c[5])+checkout
def behind(late=()):
    try:text=subprocess.run([sys.executable,C+"/../EVERY-WORKER-READY-AND-SELF-HEALING/unread-behind.py"],capture_output=True,text=True,timeout=120).stdout
    except(OSError,subprocess.SubprocessError):text=""
    n={}
    for m in M:
        try:a=json.load(open(O+m+"/attest.json"))
        except(OSError,ValueError):n[m]="no record";continue
        if time.time()*1000-a["wallMs"]>1_800_000:continue
        k=files(text,m,(a.get("queue") or {}).get("checkout"));n[m]="split not read" if k is None else k
    return {m:k for m,k in n.items() if (not isinstance(k,int) or k>300) and m not in late}
def free():return not landed or time.time()-landed[-1]>max(600,*[turn(m) or 0 for m in M])
FIRST=("m15","m03","m18")
def waits(m):
    """⌛️ How many of the files machine m could not send, by worker-readiness' list, live and the journals still lack; none without a list."""
    try:return sum(not os.path.lexists(R+p) for k,v in json.load(open(L+m+"-reasons.json")).items() if k.startswith("R1") for p in v)
    except(OSError,ValueError):return 0
def relieved(m):return m in LATE and any(waits(x)>=20 for x in LATE)
def order(f):n=os.path.basename(os.path.dirname(f))[:3];return (FIRST.index(n) if n in FIRST else len(FIRST),os.path.getmtime(f))
def watched(now=None):
    """👀️ Whether somebody watches: watch-all.py, which lives only as long as the session of change-sets, has touched relief-present.txt within 40 minutes."""
    try:return (now or time.time())-os.path.getmtime(C+"/relief-present.txt")<2400
    except OSError:return False
def land():
    if not watched() or behind(LATE):return
    if not GATE.acquire(blocking=False):return
    try:land_held()
    finally:GATE.release()
def land_held():
    for f in sorted(glob.glob(L+"m[0-9][0-9]-held-*-stage/stage.json"),key=order):
        n=os.path.basename(os.path.dirname(f));tonight=n in NIGHT
        if os.path.isfile(C+"/relief-hold.txt") and n in open(C+"/relief-hold.txt").read().split() or os.path.isfile(C+"/relief-rest.txt") and n[:3] in open(C+"/relief-rest.txt").read().split() or n in told or not(tonight or n[:3] in M and n[:3] not in DANGER) or glob.glob(L+n+"-rollback-*") or not 25<time.time()-os.path.getmtime(f)<2*86400:continue
        if time.time()-RULE.get("at",0)>3600:RULE.update(at=time.time(),both=RULE["shared"]())
        P=list(json.load(open(f))["bases"]);w=RULE["why_not"](P,time.localtime().tm_hour,None if tonight else turn(n[:3]),set() if tonight else RULE["both"],time.time()-landed[-1] if landed else None,max(turn(m) or 0 for m in M),behind(LATE),relieved(n[:3]))
        if w=="over 100 files":told.add(n);say(n,"FOR THE MAIN SESSION:",w)
        if w or not all(p.startswith(".🧬semio/🦑️repo/🎫️tickets/") for p in P):continue
        told.add(n);v=subprocess.run([sys.executable,"-I",PARENT+"vet-held.py",n],cwd=R,capture_output=True,text=True)
        if v.returncode or v.stdout.strip()!="OK":say(n,"FOR THE MAIN SESSION:",(v.stdout+v.stderr).strip()[-200:]);continue
        if DRY:say(n,"would land",len(P),"ticket files");return
        if not start:start.update({m:queue(m) for m in LATE})
        landed.append(time.time());x=subprocess.run([sys.executable,"-I",PARENT+"apply-stage.py",n,"--write"],cwd=R,capture_output=True,text=True,timeout=1200);L_=(x.stdout+x.stderr).strip().split("\n");why=next((l for l in L_ if l.startswith("STOP")),L_[-1])[:300]
        if x.returncode:landed.pop();refused(n,why)
        else:held.append(time.time());say(n,len(P),"files landed, exit 0 |",why,"| queues before the first",start,"now",{m:queue(m) for m in LATE})
        return
if "--once" in sys.argv:m=sys.argv[sys.argv.index("--once")+1];visit(m,turn(m) or 0);sys.exit()
def safely(m,t):
    try:visit(m,t)
    except Exception as e:say(m,"FAILED",repr(e)[:200])
if "--test" in sys.argv:test();sys.exit()
now=high({m:turn(m) for m in M})
if now:say("NOT STARTED, rounds above the limit:",now);sys.exit(5)
say("started, pid",os.getpid(),"dry" if DRY else "",{m:round(turn(m) or -1) for m in M});end=time.time()+float(sys.argv[1])*3600;going=None
while time.time()<end:
    T={m:turn(m) for m in M}
    now=high(T)
    if not now and len(held)>=2 and time.time()-held[1]>600 and not start.get("checked"):
        start["checked"]=True;now=worse({m:start[m] for m in LATE},{m:queue(m) for m in LATE});say("figures after two landings, round s:",{m:round(turn(m) or -1) for m in LATE});say("queues after two landings:",{m:(start[m],queue(m)) for m in LATE},"larger" if now else "not larger")
    if now:
        GATE.acquire(timeout=1800)
        say("ENDED, rounds above the limit:",now)
        with open(TOLD,"a") as f:f.write(json.dumps({"at":time.strftime("%d %H:%M:%S"),"ended":now})+"\n")
        sys.exit(5)
    if time.time()-stamp>600:
        stamp=time.time()
        with open(L+"rounds.tsv","a") as f:print(time.strftime("%d %H:%M"),*(f"{m}={T[m]:.0f}" if T[m] else m+"=-" for m in M),sep="\t",file=f)
    rest_=open(C+"/relief-rest.txt").read().split() if os.path.isfile(C+"/relief-rest.txt") else [];due=[m for m in M if m not in rest_ and T[m] and T[m]>60 and time.time()-last.get(m,0)>2700]
    if due and copies()<2 and not(going and going.is_alive()):
        m=max(due,key=lambda m:T[m]);last[m]=time.time()
        going=threading.Thread(target=safely,args=(m,T[m]),daemon=True);going.start()
    try:land()
    except Exception as e:say("LANDING FAILED",repr(e)[:200])
    time.sleep(30)
GATE.acquire(timeout=1800);say("ended after its hours")

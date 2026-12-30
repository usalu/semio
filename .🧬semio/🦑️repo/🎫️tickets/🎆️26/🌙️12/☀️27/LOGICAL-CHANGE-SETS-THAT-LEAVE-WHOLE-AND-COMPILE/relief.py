"""🛟️ Relieves machines whose waiting files make their rounds slow: when the last round of a machine took over 60 s and its last visit is 45 minutes old, waiting-files.py copies what is young (reads only) and builds whole stages of new files, waiting-tickets.py those of ticket files. Ticket notes land by land-rule.py (at night; by day only shared tickets or those of a slow machine); the stages in night-grants.txt, named by the main session, only at night, also from a machine on the danger list. It lands one kind of stage, by the main session's word of 30 December: mNN-held-N-stage, when vet-held.py says OK right before, one per round of the slowest sender and ten minutes apart at least, at most 100 files each, never from a machine on the danger list; a refused one is only named; after each visit, and once more seven minutes later, follow-up.py brings the author's later edits to files the hub had brought in, inside the same limit. Nothing lands while a sending machine still has over 300 entries to take in: every landing goes to all of them. One machine at a time, never a third copy on the hub, only machines that send and may be read. Every visit writes the round time before and the counts to relief.log, and the round time of all machines every ten minutes to rounds.tsv.
Usage: python3 -I relief.py <hours> [--once <m18>]"""
import glob,json,os,subprocess,sys,threading,time
os.environ.update(GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false")
C=os.path.dirname(os.path.abspath(__file__));L=os.path.expanduser("~/.local/share/semio/");O="/Users/Shared/semio-store/v1/origins/g1-";M=["m21","m15","m18","m03","m10","m07","m16"];LOG=L+"relief.log";last={};stamp=0;landed=[];told=set();GATE=threading.Lock();NIGHT=set(open(C+"/night-grants.txt").read().split()) if os.path.isfile(C+"/night-grants.txt") else set();RULE={};exec(open(C+"/land-rule.py",encoding="utf8").read().split('\nif "--test"')[0],RULE);R="/Users/ueli/Documents/semio/";PARENT=os.path.normpath(C+"/../../☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE")+"/";DANGER={"m02","m06","m08","m11","m17","m20","m22"}
def turn(m):
    try:o=json.load(open(O+m+"/activity.json"));return o["turnMs"]/1000 if time.time()*1000-o["wallMs"]<300_000 else None
    except(OSError,ValueError,KeyError):return None
def say(*a):
    with open(LOG,"a") as f:print(time.strftime("%d %H:%M"),*a,file=f)
def copies():return sum("slow-copy.py" in l or "copy-others" in l for l in subprocess.run(["ps","-A","-o","command"],capture_output=True,text=True,errors="replace").stdout.split("\n") if "python" in l.lower())
def visit(m,t):
    r=subprocess.run([sys.executable,"-B","-I",C+"/waiting-files.py",m,"720","--stages"],capture_output=True,text=True,timeout=3000);x=[l for l in r.stdout.split("\n") if "waiting NEW" in l or "STAGES" in l or "COPY FAILED" in l];y=subprocess.run([sys.executable,"-B","-I",C+"/waiting-tickets.py",m],capture_output=True,text=True,timeout=600).stdout.strip().split("\n")[-1] if r.returncode==0 else ""
    say(m,"round before",round(t),"s |"," | ".join(x)[:600],"|",y[:300])
    if r.returncode or m in DANGER:return
    for wait in(0,420):
        time.sleep(wait)
        with GATE:
            for _ in range(80):
                if free() and not behind():break
                time.sleep(15)
            else:say(m,"follow-up waits: machines still take in",behind());continue
            f=subprocess.run([sys.executable,"-B","-I",C+"/follow-up.py",m,"--write"],capture_output=True,text=True,timeout=1800);a=(f.stdout+f.stderr).strip()[-400:]
            if " LIVE True " in a:landed.append(time.time())
        say(m,"follow-up:",a)
def behind():
    n={}
    for m in M:
        try:a=json.load(open(O+m+"/attest.json"))
        except(OSError,ValueError):continue
        if time.time()*1000-a["wallMs"]<600_000:n[m]=(a.get("queue") or {}).get("incoming") or 0
    return {m:k for m,k in n.items() if k>300}
def free():return not landed or time.time()-landed[-1]>max(600,*[turn(m) or 0 for m in M])
def land():
    if behind():return
    if not GATE.acquire(blocking=False):return
    try:land_held()
    finally:GATE.release()
def land_held():
    for f in sorted(glob.glob(L+"m[0-9][0-9]-held-*-stage/stage.json"),key=os.path.getmtime):
        n=os.path.basename(os.path.dirname(f));tonight=n in NIGHT
        if n in told or not(tonight or n[:3] in M and n[:3] not in DANGER) or glob.glob(L+n+"-rollback-*") or not 25<time.time()-os.path.getmtime(f)<2*86400:continue
        if time.time()-RULE.get("at",0)>3600:RULE.update(at=time.time(),both=RULE["shared"]())
        P=list(json.load(open(f))["bases"]);w=RULE["why_not"](P,time.localtime().tm_hour,None if tonight else turn(n[:3]),set() if tonight else RULE["both"],time.time()-landed[-1] if landed else None,max(turn(m) or 0 for m in M),behind())
        if w=="over 100 files":told.add(n);say(n,"FOR THE MAIN SESSION:",w)
        if w:continue
        told.add(n);v=subprocess.run([sys.executable,"-I",PARENT+"vet-held.py",n],cwd=R,capture_output=True,text=True)
        if v.returncode or v.stdout.strip()!="OK":say(n,"FOR THE MAIN SESSION:",(v.stdout+v.stderr).strip()[-200:]);continue
        landed.append(time.time());x=subprocess.run([sys.executable,"-I",PARENT+"apply-stage.py",n,"--write"],cwd=R,capture_output=True,text=True,timeout=1200);say(n,len(P),"files landed, exit",x.returncode,"|",((x.stdout+x.stderr).strip().split("\n") or [""])[-1][:300]);return
if "--once" in sys.argv:m=sys.argv[sys.argv.index("--once")+1];visit(m,turn(m) or 0);sys.exit()
def safely(m,t):
    try:visit(m,t)
    except Exception as e:say(m,"FAILED",repr(e)[:200])
end=time.time()+float(sys.argv[1])*3600;going=None
while time.time()<end:
    T={m:turn(m) for m in M}
    if time.time()-stamp>600:
        stamp=time.time()
        with open(L+"rounds.tsv","a") as f:print(time.strftime("%d %H:%M"),*(f"{m}={T[m]:.0f}" if T[m] else m+"=-" for m in M),sep="\t",file=f)
    due=[m for m in M if T[m] and T[m]>60 and time.time()-last.get(m,0)>2700]
    if due and copies()<2 and not(going and going.is_alive()):
        m=max(due,key=lambda m:T[m]);last[m]=time.time()
        going=threading.Thread(target=safely,args=(m,T[m]),daemon=True);going.start()
    try:land()
    except Exception as e:say("LANDING FAILED",repr(e)[:200])
    time.sleep(30)

"""🚦️ Guards the eight sending Macs after a new start of their sync, by the standing word of the coordinating session (1 January 2027, about 07:25): two minutes after the start the ground is read; "unsealed" gives that Mac alone `sync-off`, at once. With a good ground it follows for ten minutes what the Mac sends: a file counts as old when its own modification time there lies more than an hour before the start and its text is not just its base again; from the third old file on, or from 400 entries whose age cannot be read, `sync-off` as well. Once per Mac, never `sync-on`, never another machine; a sync that is off already is left alone. What was set aside since the start is secured by `new-start-guard.py`. Usage: sender-start-guard.py <hours> [--machines a,b] [--store <origins>] [--mesh <command>] [--wait 120] [--follow 600] [--every 3]"""
import json,os,posixpath,re,subprocess,sys,threading,time
A=sys.argv;opt=lambda n,d:A[A.index(n)+1] if n in A else d
ALLOWED={"g1-m01","g1-m07","g1-m10","g1-m14","g1-m15","g1-m16","g1-m18","g1-m21"};S=opt("--store","/Users/Shared/semio-store/v1/origins").rstrip("/")+"/";MESH=opt("--mesh",os.path.expanduser("~/Library/Application Support/semio/fleet/mesh/mesh.sh"));W=[m for m in opt("--machines",",".join(sorted(ALLOWED))).split(",") if m in ALLOWED];WAIT,FOLLOW,EVERY=(float(opt(n,d)) for n,d in(("--wait","120"),("--follow","600"),("--every","3")))
say=lambda *a:print(time.strftime("%d. %T"),*a,flush=True);T=lambda ms:time.strftime("%T",time.localtime(ms/1000));off=set();lock=threading.Lock()
def rd(m,f):
    try:return json.load(open(S+m+"/"+f))
    except(OSError,ValueError):return {}
def sizes(m):
    d=S+m+"/segments/"
    try:return {n:os.path.getsize(d+n) for n in os.listdir(d) if n.endswith(".jsonl") and not n.startswith("._")}
    except OSError:return {}
def mesh(m,verb,inp=None):
    try:
        r=subprocess.run([MESH,"call",m,verb],input=None if inp is None else json.dumps(inp,ensure_ascii=False).encode(),stdin=subprocess.DEVNULL if inp is None else None,capture_output=True,timeout=60);t=r.stdout.decode("utf8","replace");return json.JSONDecoder().raw_decode(t[t.find('{"ok"'):])[0]
    except(OSError,ValueError,subprocess.TimeoutExpired)as e:return {"ok":False,"why":repr(e)[:160]}
def switch(m,why):
    with lock:
        if m in off:return
        for n in range(5):
            r=mesh(m,"sync-off")
            if r.get("ok"):off.add(m);say("RING sync-off",m,"|",why);return
            say("RING SYNC-OFF FAILED, trying again",m,str(r)[:200]);time.sleep(3)
def fresh(m,at):
    out=[]
    for n,size in sizes(m).items():
        if size<=at.get(n,0):continue
        with open(S+m+"/segments/"+n,"rb") as f:
            f.seek(at.get(n,0));b=f.read();cut=b.rfind(b"\n")+1
        at[n]=at.get(n,0)+cut
        for l in b[:cut].split(b"\n"):
            try:e=json.loads(l)
            except ValueError:continue
            if e.get("path") and e.get("hlc"):out.append(e)
    return out
def ages(m,P):
    D=sorted({posixpath.dirname(p) for p in P});F={}
    for i in range(0,len(D),150):
        for x in (mesh(m,"listing",{"dirs":D[i:i+150]}).get("result") or {}).get("rows",[]):
            for n,k,_,ms in x.get("entries",[]):
                if k=="f":F[(x["dir"]+"/" if x["dir"] else "")+n]=ms
    return F
def follow(m,since,at):
    say("RING",m,"new start of the sync at",T(since));began=time.time();g=None
    while time.time()-began<WAIT+180:
        a=rd(m,"attest.json")
        if rd(m,"activity.json").get("stage")=="sync-paused" or off&{m}:say(m,"its sync is off, nothing done");return
        g=a.get("publishGround") if (a.get("wallMs") or 0)>since+min(30000,WAIT*500) else None
        if time.time()*1000>=since+WAIT*1000 and g is not None:break
        time.sleep(EVERY)
    if g!="ok":
        if g is None:say("RING",m,"has published no ground five minutes after its start; nothing switched, please look");return
        switch(m,f"its ground is {g} after the new start of {T(since)}");return
    say(m,"came back able to send; following what it sends");old={};young=unknown=total=0
    while time.time()*1000<since+FOLLOW*1000:
        E=[e for e in fresh(m,at) if int(e["hlc"][:13])>=since];total+=len(E);E=[e for e in E if e.get("operation")=="put" and e.get("sha256")!=e.get("base")]
        if E:
            F=ages(m,{e["path"] for e in E})
            for e in E:
                t=F.get(e["path"])
                if t is None:unknown+=1
                elif t<since-3600000:old[e["path"]]=t
                else:young+=1
        if len(old)>=3 or unknown>=400:
            switch(m,f"sends old work after the new start: {len(old)} old files, {young} of the last hour, {unknown} of unknown age; first: "+"; ".join(f"{p[-70:]} of {time.strftime('%d.%m. %T',time.localtime(t/1000))}" for p,t in list(old.items())[:3]));return
        time.sleep(max(EVERY,1))
    say("RING",m,f"ten minutes over, left on: {total} entries sent, {young} files of the last hour, {len(old)} old, {unknown} of unknown age")
if __name__=="__main__":
    at={m:rd(m,"activity.json").get("startedMs") for m in W};base={m:sizes(m) for m in W};twice={};runs=[];say("guarding"," ".join(f"{m}:{T(at[m]) if at[m] else '-'}" for m in W));end=time.time()+float(A[1])*3600
    while time.time()<end:
        for m in W:
            s=rd(m,"activity.json").get("startedMs")
            if not s:continue
            if at[m] is None:at[m]=s
            elif s<=at[m]+5000:
                twice.pop(m,None);base[m]=sizes(m)
            elif twice.get(m)!=s:twice[m]=s
            else:
                at[m]=s;twice.pop(m);t=threading.Thread(target=follow,args=(m,s,dict(base[m])),daemon=True);t.start();runs.append(t)
        time.sleep(EVERY)
    for t in runs:t.join(900)
    say("guard over; switched off:",sorted(off) or "none")

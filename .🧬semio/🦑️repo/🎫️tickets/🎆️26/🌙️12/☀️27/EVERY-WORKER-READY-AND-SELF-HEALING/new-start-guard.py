"""🆕️ Watches for a new start of the sync on any Mac (`startedMs` of its published activity). At once, and then every minute for twelve minutes, it lists what that sync has set aside since the start, secures each text no journal knows, by sum, on the hub (`set-aside-secured/<mac>/`), and rings. It reads only: no restart, no `sync-off`, nothing moved (other guards do that under their own words). It names the order that came before: from the records of the healers and the gate log of the Mac. It also rings once when a sync that reported has been silent for more than ten minutes, and again when it is back. What looks like a key is counted, not kept; texts above 1 MiB are named. Usage: new-start-guard.py <hours> | --try <g1-m10>"""
import base64,glob,hashlib,json,os,re,subprocess,sys,threading,time
os.environ["SEMIO_LANGUAGE"]="en";R="/Users/ueli/Documents/semio";B="/Users/Shared/semio-store/v1/";O=B+"origins/";S=os.path.expanduser("~/.local/share/semio/set-aside-secured/");say=lambda *a:print(time.strftime("%d. %T"),*a,flush=True);T=lambda ms:time.strftime("%d. %T",time.localtime(ms/1000))
SECRET=re.compile(rb"-----BEGIN [A-Z ]*PRIVATE KEY-----|\bsk-ant-[A-Za-z0-9_-]{20,}|\bghp_[A-Za-z0-9]{30,}|\bgithub_pat_|\bAKIA[0-9A-Z]{16}\b")
def call(m,verb,inp=None):
    for n in range(3):
        try:
            q=subprocess.run(["repo","fleet","mesh","call",m,verb,"--json"]+([] if inp is None else ["--input="+json.dumps(inp,ensure_ascii=False)]),cwd=R,capture_output=True,timeout=100).stdout.decode();d=json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]
            if d["ok"]:return d["result"]
        except Exception:pass
        time.sleep(3)
    return None
def started(m):
    try:return json.load(open(O+m+"/activity.json")).get("startedMs")
    except(OSError,ValueError):return None
def known(shas):
    f=set()
    for p in glob.glob(O+"*/segments/*.jsonl"):
        if "/._" in p:continue
        for l in open(p,errors="replace"):
            i=l.find('"sha256":"')
            if i>0 and l[i+10:i+74] in shas:f.add(l[i+10:i+74])
    return f
def sweep(m,since,seen,c):
    after=None;new=[]
    while True:
        r=call(m,"lost",{"op":"list","sinceMs":since-7200000,"limit":100,**({"after":after} if after else {})})
        if r is None:say("RING",m,"does not answer, cannot look");return
        new+=[x for x in r["rows"] if x.get("sha256") and (x.get("writtenMs") or 0)>=since and x["round"] not in seen];n=r.get("next")
        if not n or n==after:break
        after=n
    if not new:return
    k=known({x["sha256"] for x in new});D=S+m+"/";os.makedirs(D,exist_ok=True,mode=0o700)
    for x in new:
        if x["sha256"] in k:seen.add(x["round"]);c["sent once"]+=1;continue
        if x["bytes"]>2**20:seen.add(x["round"]);c["above 1 MiB"]+=1;say(m,"above 1 MiB, not readable:",x["path"]);continue
        y=next(iter((call(m,"lost",{"op":"read","rounds":[x["round"]]}) or {}).get("rows",[])),{})
        if "base64" not in y:continue
        b=base64.b64decode(y["base64"])
        if hashlib.sha256(b).hexdigest()!=x["sha256"]:continue
        seen.add(x["round"])
        if SECRET.search(b):c["looks like a secret"]+=1;continue
        if not os.path.exists(D+x["sha256"]):open(D+x["sha256"],"wb").write(b);open(D+x["sha256"]+".path","w",encoding="utf8").write(x["path"]+"\n"+x["round"]+"\n")
        c["own, secured"]+=1
def orders(m,since,log=None):
    o=[]
    for p in glob.glob(B+"fleet/heal/audit/*.jsonl"):
        if "/._" in p or os.path.getmtime(p)*1000<since-900000:continue
        with open(p,"rb") as f:
            f.seek(max(0,os.path.getsize(p)-3000000))
            for l in f.read().decode("utf8","replace").split("\n"):
                try:e=json.loads(l)
                except ValueError:continue
                if e.get("peer")==m and since-900000<=(e.get("atMs") or 0)<=since+60000 and e.get("outcome")!="held" and any(w in str(e.get("action")) for w in("rebaseline","restart","adopt","sync-")):o.append((e["atMs"],"healer on "+str(e.get("healer")),e["action"],e.get("outcome")))
    for f in (log or {}).get("files",[]):
        for l in f.get("tail") or []:
            try:e=json.loads(l)
            except ValueError:continue
            if e.get("verb") in("rebaseline","restart-replica","adopt","sync-on","sync-off","resume") and since-900000<=(e.get("atMs") or 0)<=since+60000:o.append((e["atMs"],"gate, called by "+str(e.get("peer") or e.get("caller")),e["verb"],"ok" if e.get("ok") else e.get("ok")))
    return sorted(set(o))
def follow(m,since):
    import collections;c=collections.Counter();seen=set();say("RING",m,"new start of the sync at",T(since));lg=call(m,"log")
    for f in (lg or {}).get("files",[]):
        if f["name"]=="attempts.txt":say(m,"attempts:",(f["tail"] or [])[-3:])
    w=orders(m,since,lg);say("RING",m,"ordered by:",[(T(t),by,a,r) for t,by,a,r in w] or "no order found in the 15 minutes before (crash, its own watchdog or its person)")
    while time.time()*1000<since+720000:
        t=time.time();n=c["own, secured"];sweep(m,since,seen,c)
        if c["own, secured"]>n:say("RING",m,"own texts set aside and secured so far",c["own, secured"])
        time.sleep(max(5,60-(time.time()-t)))
    sweep(m,since,seen,c);say("RING",m,"twelve minutes over:",dict(c) or "nothing was set aside")
if sys.argv[1]=="--orders":print([(T(t),by,a,r) for t,by,a,r in orders(sys.argv[2],float(sys.argv[3]))]);sys.exit()
if sys.argv[1]=="--try":
    import collections;c=collections.Counter();seen=set();m=sys.argv[2];print(m,"started",T(started(m)));sweep(m,(time.time()-float(sys.argv[3])*3600)*1000,seen,c);print(dict(c));sys.exit()
M=sorted(x for x in os.listdir(O) if re.fullmatch(r"g1-m\d\d",x));at={m:started(m) for m in M};quiet=set()
def beat(m):
    try:return json.load(open(O+m+"/activity.json")).get("wallMs") or 0
    except(OSError,ValueError):return 0
live={m for m in M if time.time()*1000-beat(m)<600000};say("watching",len(M),"Macs; silent from the start:",sorted(set(M)-live));end=time.time()+float(sys.argv[1])*3600
while time.time()<end:
    for m in M:
        s=started(m)
        if s and s!=at[m]:
            if at[m] is None or s>at[m]:threading.Thread(target=follow,args=(m,s)).start()
            at[m]=s
        if m in live:
            q=time.time()*1000-beat(m)>600000
            if q and m not in quiet:quiet.add(m);say("RING",m,"its sync has been silent for ten minutes, last sign",T(beat(m)))
            elif not q and m in quiet:quiet.discard(m);say("RING",m,"its sync reports again")
    time.sleep(3)
say("time is over")

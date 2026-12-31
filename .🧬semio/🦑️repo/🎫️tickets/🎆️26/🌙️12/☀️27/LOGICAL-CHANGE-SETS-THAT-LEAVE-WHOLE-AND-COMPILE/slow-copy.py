"""⏱️ Copies a machine's own files of the last minutes into its database `<m>-unsent.sqlite`: every folder the database knows from the last days or the machine sent from (and the one above), newest folders first, one question at a time. A machine hands out at most 3 MB per answer and names what it left out in `rest`; that is asked again, so nothing is lost silently, and the end line counts what was named but never came. Only new texts are fetched: files whose time and size the database has already are passed over. Reads the machine only. A text the machine has replaced since stays in `texts` and is noted in `earlier`; `files` holds what lies there now.
Usage: python3 -I slow-copy.py <m20> <minutes back> [days of known folders=2] [pause between questions in s=0]"""
import base64,hashlib,json,os,sqlite3,subprocess,sys,time,zlib
os.environ.update(GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false")
m,back=sys.argv[1],float(sys.argv[2]);days=float(sys.argv[3]) if len(sys.argv)>3 else 2;pause=float(sys.argv[4]) if len(sys.argv)>4 else 0
R="/Users/ueli/Documents/semio/";env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"};sha=lambda b:hashlib.sha256(b).hexdigest();say=lambda *a:print(time.strftime("%T"),m,*a,flush=True)
def calm():
    """🤫️ Waits while the main session's mark file lies there."""
    while os.path.exists(os.path.expanduser("~/.local/share/semio/hub-slots/quiet")):time.sleep(10)
def one_question(machine):
    """🎟️ One question at a time per machine: whoever holds its file asks, the others wait."""
    import fcntl
    h=open(os.path.expanduser("~/.local/share/semio/mesh-one-"+machine.replace("g1-","")+".lock"),"w");fcntl.flock(h,fcntl.LOCK_EX);return h
def call(verb,question):
    calm()
    for turn in range(3):
        try:
            with one_question(m):text=subprocess.run(["repo","fleet","mesh","call","g1-"+m,verb,"--input=-","--json","--language=en"],input=json.dumps(question,ensure_ascii=False).encode(),capture_output=True,timeout=170,env=env,cwd=R).stdout.decode()
            time.sleep(pause)
            return json.JSONDecoder().raw_decode(text[text.index('{"'):])[0]["result"]
        except(ValueError,KeyError,subprocess.TimeoutExpired):time.sleep(5)
    return None
def everything(verb,key,items,size):
    left=list(items)
    while left:
        part,left=left[:size],left[size:];answer=call(verb,{key:part})
        if answer is None:yield None,part;continue
        rest=[r if isinstance(r,str) else r.get("dir") or r.get("path") for r in answer.get("rest") or []];yield answer["rows"],[]
        if len(rest)<len(part):left=rest+left
        else:yield None,rest
import re
PRIVATE=re.compile(r"(^|/)(\.env[^/]*|\.npmrc|\.netrc|secrets?|id_(rsa|ed25519|ecdsa)|credentials[^/]*|\.cache|\.git)(/|$)|\.(pem|key|p12|pfx|jks)$|settings\.local\.json$")
import fcntl
one=open(os.path.expanduser("~/.local/share/semio/")+m+"-unsent.lock","w")
for _ in range(180):
    try:fcntl.flock(one,fcntl.LOCK_EX|fcntl.LOCK_NB);break
    except BlockingIOError:time.sleep(10)
else:say("another copy of this machine runs for over 30 minutes");sys.exit(4)
db=sqlite3.connect(os.path.expanduser("~/.local/share/semio/")+m+"-unsent.sqlite",timeout=300)
for q in("files(path text primary key,sha256 text,bytes integer,mtime_ms integer,live_sha256 text)","texts(sha256 text primary key,z blob)","left_out(path text primary key,why text)"):db.execute("create table if not exists "+q)
folders={};known={p:(int(w),b) for p,w,b in db.execute("select path,mtime_ms,bytes from files")}
for p,(w,_) in known.items():
    if w>(time.time()-days*86400)*1000 and "⚡️cache" not in p:d=os.path.dirname(p);folders[d]=max(folders.get(d,0),w)
import glob
for f in glob.glob(f"/Users/Shared/semio-store/v1/origins/g1-{m}/segments/*.jsonl"):
    if "/._" in f or os.path.getmtime(f)<time.time()-days*86400:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"hlc":"');w=int(l[i+7:i+20]) if i>=0 and l[i+7:i+20].isdigit() else 0
        if w>(time.time()-days*86400)*1000:
            j=l.find('"path":"');q=l[j+8:l.find('"',j+8)]
            if not q.startswith(".git/") and "⚡️cache" not in q:
                d=os.path.dirname(q)
                for d in (d,os.path.dirname(d)):
                    if d:folders[d]=max(folders.get(d,0),w)
order=sorted(folders,key=lambda d:-folders[d]);since=(time.time()-back*60)*1000;young=[];silent=[];large=0;say("folders",len(order))
for rows,lost in everything("listing","dirs",order,120):
    silent+=lost
    for row in rows or []:
        for name,kind,size,when in row.get("entries") or []:
            if kind!="f" or when<since:continue
            p=row["dir"]+"/"+name
            if PRIVATE.search(p):continue
            if size>1048576:large+=1;db.execute("insert or replace into left_out values(?,?)",(p,"above 1 MB"))
            elif known.get(p)!=(int(when),size):young.append((when,p))
db.commit();young=[p for _,p in sorted(young,reverse=True)];say("folders without answer",len(silent),"| files to look at",len(young),"| over 1 MB",large);came=set();new=moved=0;db.execute("create table if not exists earlier(path text,sha256 text,mtime_ms integer,primary key(path,sha256))")
for rows,lost in everything("read","paths",young,60):
    for x in rows or []:
        came.add(x["path"])
        if "base64" not in x:continue
        b=base64.b64decode(x["base64"]);s=sha(b);p=x["path"]
        if s!=x["sha256"]:came.discard(p);continue
        live=open(R+p,"rb").read() if os.path.isfile(R+p) else None
        if b==live:
            old=db.execute("select sha256,mtime_ms from files where path=?",(p,)).fetchone()
            if old and old[0]!=s:db.execute("insert or ignore into earlier values(?,?,?)",(p,*old));db.execute("update files set sha256=?,bytes=?,mtime_ms=?,live_sha256=? where path=?",(s,len(b),int(x["mtimeMs"]),s,p));moved+=1
            continue
        old=db.execute("select sha256,mtime_ms from files where path=?",(p,)).fetchone()
        if old and old[0]!=s:db.execute("insert or ignore into earlier values(?,?,?)",(p,*old))
        new+=not db.execute("select 1 from texts where sha256=?",(s,)).fetchone();db.execute("insert or ignore into texts values(?,?)",(s,zlib.compress(b,6)));db.execute("insert or replace into files values(?,?,?,?,?)",(p,s,len(b),int(x["mtimeMs"]),sha(live) if live is not None else None))
    db.commit();say("read",len(came),"of",len(young),"| new texts",new)
missing=[p for p in young if p not in came];say("END new texts",new,"| took live's text since",moved,"| named but never came",len(missing),missing[:5],"| folders without answer",len(silent))

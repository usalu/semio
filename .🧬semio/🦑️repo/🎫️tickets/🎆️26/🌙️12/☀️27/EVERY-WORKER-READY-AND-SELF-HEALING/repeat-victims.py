"""🎯️ Counts on the sending Macs every own text that was set aside because the hub sent an unchanged file once more. A repeat is a `put` of g1-server whose text is already the newest of that path in the journals. Only when there was one does it ask the Macs what they set aside (verb `lost`, op `list`, then `read`; nothing changes there); a text counts as own when its sum stands in no journal. Secures it by sum, says how many of its lines are missing in that Mac's file of now, and writes RING with Mac, minute and path. Begins with what happened since <dd.mm.yyyy HH:MM>. Usage: repeat-victims.py <hours> <since> <log> <g1-m01>…"""
import base64,glob,hashlib,json,os,re,subprocess,sys,time
os.nice(max(0,10-os.nice(0)));os.environ["SEMIO_LANGUAGE"]="en";R="/Users/ueli/Documents/semio";O="/Users/Shared/semio-store/v1/origins/";D=os.path.expanduser("~/.local/share/semio/set-aside-secured/");end=time.time()+float(sys.argv[1])*3600;since=int(time.mktime(time.strptime(sys.argv[2],"%d.%m.%Y %H:%M"))*1000);LOG=sys.argv[3];M=sys.argv[4:]
SECRET=re.compile(rb"-----BEGIN [A-Z ]*PRIVATE KEY-----|\bsk-ant-[A-Za-z0-9_-]{20,}|\bghp_[A-Za-z0-9]{30,}");FIELD=lambda l,k:(lambda i:l[i+len(k)+4:l.find('"',i+len(k)+4)] if i>=0 else "")(l.find('"'+k+'":"'));short=lambda s:int(s[:15],16) if s else 0
def say(*a):
    t=time.strftime("%d. %T ")+" ".join(map(str,a));open(LOG,"a",encoding="utf8").write(t+"\n");print(t,flush=True)
at={};head={};sums=set();late=[];repeats={};seen=set()
def read():
    new=[]
    for f in glob.glob(O+"*/segments/*.jsonl"):
        n=os.path.basename(f)
        if n.startswith("._"):continue
        size=os.path.getsize(f);a=at.get(f,0)
        if size<=a:continue
        o=f.split("/")[-3]
        with open(f,"rb") as h:
            h.seek(a)
            for b in h:
                if not b.endswith(b"\n"):break
                a+=len(b);l=b.decode("utf8","replace");t=FIELD(l,"hlc")
                if not t:continue
                s=short(FIELD(l,"sha256"))
                if s:sums.add(s)
                new.append((t,o,json.loads('"'+FIELD(l,"path")+'"') if "\\" in FIELD(l,"path") else FIELD(l,"path"),s,FIELD(l,"operation")))
        at[f]=a
    return new
def take(E):
    n=0
    for t,o,p,s,op in sorted(E):
        k=hash(p);h=head.get(k)
        if op=="put" and o=="g1-server" and h is not None and h[1]==s and int(t[:13])>=since:repeats[(int(t[:13]),p)]=t;n+=1
        if h is None or t>h[0]:head[k]=(t,s if op=="put" else 0)
    return n
def call(m,verb,inp):
    for k in range(3):
        try:
            q=subprocess.run(["repo","fleet","mesh","call",m,verb,"--json","--input="+json.dumps(inp,ensure_ascii=False)],cwd=R,capture_output=True,timeout=100).stdout.decode();return json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]["result"]
        except(ValueError,KeyError,OSError,subprocess.TimeoutExpired):time.sleep(4)
    return None
flat=lambda b:{"".join(l.split()) for l in b.decode("utf8","replace").split("\n")}-{""}
def look(m,t0):
    after=None;X=[]
    while True:
        r=call(m,"lost",{"op":"list","sinceMs":t0-600000,"limit":200,**({"after":after} if after else {})})
        if r is None:say(m,"does not answer");return None
        X+=r["rows"];n=r.get("next")
        if not n or n==after:break
        after=n
    hit=[x for x in X if (m,x["round"]) not in seen and x.get("origin")=="g1-server" and (int(x["round"][:13]),x["path"]) in repeats];own=0
    for x in hit:
        seen.add((m,x["round"]));known=short(x.get("sha256") or "") in sums
        if known:continue
        own+=1;y=next(iter((call(m,"lost",{"op":"read","rounds":[x["round"]]}) or {}).get("rows",[])),{}) if x["bytes"]<=1<<20 else {};w="not readable, "+str(x["bytes"])+" bytes"
        if "base64" in y:
            b=base64.b64decode(y["base64"]);k=hashlib.sha256(b).hexdigest();z=next(iter((call(m,"read",{"paths":[x["path"]]}) or {}).get("rows",[])),{})
            if k==x["sha256"] and not SECRET.search(b):
                os.makedirs(D+m,exist_ok=True,mode=0o700)
                if not os.path.exists(D+m+"/"+k):open(D+m+"/"+k,"wb").write(b);open(D+m+"/"+k+".path","w",encoding="utf8").write(x["path"]+"\n"+x["round"]+"\n")
                w="secured "+k[:12]
            if "base64" in z:w+=f", {len(flat(b)-flat(base64.b64decode(z['base64'])))} of {len(flat(b))} lines are not in the file there now"
        say("RING",m,"own text replaced by a repeat at",time.strftime("%d. %T",time.localtime((x.get("writtenMs") or 0)/1000)),"|",w,"|",x["path"])
    return len(hit),own
E=read();n=take([e for e in E if int(e[0][:13])<since])*0+take([e for e in E if int(e[0][:13])>=since]);del E;say("journals read; repeats of the hub since",sys.argv[2],n,"paths",len({p for _,p in repeats}))
t0=since
while time.time()<end:
    if n:
        began=int(time.time()*1000);say("repeats",n,"| per Mac (set aside by one, own among them):",{m:look(m,t0) for m in M});t0=began
    time.sleep(120)
    try:n=take(read())
    except OSError as e:say("store not readable",repr(e)[:80]);n=0
    if n:time.sleep(60)

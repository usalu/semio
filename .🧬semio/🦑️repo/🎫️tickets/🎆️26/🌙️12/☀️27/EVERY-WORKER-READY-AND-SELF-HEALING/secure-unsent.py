#!/usr/bin/env python3
"""🧷️ Keeps a copy on the hub of every text of a Mac that no journal carries: new files, and changed files whose text no journal has. Reads over the mesh only (`listing`, `read`); nothing is written on a Mac and nothing is laid on live. A text goes to `~/.local/share/semio/own-texts-secured/<mac>/<sum>` with its path and time beside it, below 1 MiB. Only listed, never copied: larger files, names that look like a key, texts that hold one. Left out and counted: what live's rules ignore, `.cache`. Same questions as own-texts.py (fast-landings) and every-new-file.py (live-is-whole).
A file counts as perhaps changed when its size is none a journal or live knows for that path, or when it was written more than ten minutes after the last put of that path and since <SINCE>, or since the last whole look. So an edit that keeps the size, made within ten minutes of an arrival, is not seen.
Writes `own-texts-record/<mac>.tsv` (path, sum, time, bytes, state) and `own-texts-record/last.json`: for every Mac of the store when it was last looked at whole, how many files, and what is not secured and why.
Usage: secure-unsent.py list <m01> <list.json> | look [<m01>…] (whole) | round [<m01>…] (only the folders with something written in the last two days, as the last look found them, and what is young below them) | every <hours> (a round at all Macs of the store each hour, between 1 and 6 at night the whole look once; a Mac that is not asked is said by name) | settle [<m01>…] (mark what was sent since) | conflicts (only the lists the Macs publish; also part of every round) | compare <files before> <files after> [lines] (what vanished or changed on a Mac between two whole looks, what of it the journals brought, what went back to an earlier text, and what nothing explains) | test. A whole look pauses while the small Macs wait longer than 250 ms for the store (200 ms when it looks at m10 or m15, whose sync opens every journal in every pass; for m21 only while its sync is on), asks again every forty seconds, and ends after half an hour of that, saying how far it came. One Mac at a time."""
import base64,collections,glob,gzip,hashlib,importlib.util,json,os,re,subprocess,sys,time
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/";LIVE="/Users/ueli/Documents/semio/";HOME=os.path.expanduser("~/.local/share/semio/own-texts-secured/");RECORD=os.path.expanduser("~/.local/share/semio/own-texts-record/")
STORE="/Users/Shared/semio-store/v1/";MOST=1<<20;SLOW={"m10":.2,"m15":.2,"m21":.2};PATIENCE=45;ONCE={};SINCE=time.mktime((2026,12,29,0,0,0,0,0,-1));SLACK=600
KEY=re.compile(r"(^|/)(\.env[^/]*|\.npmrc|\.netrc|id_rsa|id_ed25519|known_hosts)$|\.(pem|key|p12|pfx|kdbx)$|(credential|password|passwort|secret|token)s?[^/]*\.(json|txt|ya?ml|toml|ini)$",re.I);HELD=re.compile(rb"-----BEGIN [A-Z ]*PRIVATE KEY|\bghp_[A-Za-z0-9]{30,}|\bgithub_pat_\w{30,}|\bsk-[A-Za-z0-9_-]{30,}|\bAKIA[0-9A-Z]{16}\b|\bxox[bp]-[\w-]{20,}")
ANSWER=[0,0];LOOKED=[0];INDEX={};RAW={};EVERY={};CLOSED={};MUTE={};YOUNG=2*86400
def helper(name):
    sys.dont_write_bytecode=True;s=importlib.util.spec_from_file_location(name[:-3].replace("-","_"),T+name);o=importlib.util.module_from_spec(s);s.loader.exec_module(o);return o
def own():return helper("own-texts.py")
def limit(m,root=STORE+"origins/"):
    """🐌️ The seconds of store waiting at which a look at this Mac pauses: the stricter bound of `SLOW` only for a sync that runs. `ONCE` holds an exception allowed for one Mac: its bound and the time until which the look does not give up."""
    if m in ONCE and time.time()<ONCE[m][1]:return ONCE[m][0]
    try:off=json.load(open(f"{root}g1-{m}/activity.json")).get("stage")=="sync-paused"
    except (OSError,ValueError):off=False
    return .25 if off else SLOW.get(m,.25)
def journals(root=STORE+"origins"):
    """📜️ Path to the sizes ever put and the time of the last put."""
    out={}
    for f in glob.glob(root+"/*/segments/*.jsonl"):
        if "/._" in f:continue
        with open(f,encoding="utf8",errors="replace") as h:
            for l in h:
                try:d=json.loads(l)
                except ValueError:continue
                if d.get("operation")!="put" or "path" not in d:continue
                x=out.setdefault(d["path"],[set(),0]);x[0].add(d.get("bytes"));x[1]=max(x[1],int(d["hlc"][:13])/1000)
    return out
def perhaps(p,size,at,put,live,before=None):
    """❓️ Whether a file may hold a text no journal has: "new", "changed" or None."""
    if p not in put and live is None:return "new"
    sizes,last=put.get(p,(set(),0))
    if size not in sizes and size!=live:return "changed"
    return "changed" if at>last+SLACK and at>=(before or SINCE) else None
def indexed():
    """📇️ Path to size as git's index has them: one file read, no look into the tree."""
    if not INDEX:
        p=None
        for l in subprocess.run(["git","--no-optional-locks","-c","core.quotepath=off","-C",LIVE,"ls-files","--debug"],capture_output=True,text=True).stdout.split("\n"):
            if not l.startswith("  "):p=l
            elif l.startswith("  size: "):INDEX[p]=int(l[8:].split("\t")[0])
    return INDEX
def ignored(P):
    if not P:return set()
    r=subprocess.run(["git","--no-optional-locks","-C",LIVE,"check-ignore","--no-index","--stdin","-z"],input="\0".join(P)+"\0",capture_output=True,text=True);return set(r.stdout.split("\0"))-{""}
def answers():
    """⏱️ Seconds the small running Macs wait for the store, by their own measurement (`store` of hub-calm.py, fast-landings); not known counts as too slow. Measured at most every 30 seconds."""
    if time.time()-ANSWER[0]>30:
        try:q=helper("hub-calm.py").store()[0]
        except Exception:q=None
        ANSWER[:]=[time.time(),9 if q is None else q/1000]
    return ANSWER[1]
def listing(o,m,dirs):
    import fcntl
    for k in range(3):
        with open(o.S+f"mesh-one-{m}.lock","w") as h:
            fcntl.flock(h,fcntl.LOCK_EX)
            try:q=subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--json","--language=en","--input=-"],input=json.dumps({"dirs":dirs},ensure_ascii=False).encode(),capture_output=True,timeout=90,cwd=LIVE).stdout.decode();return json.JSONDecoder().raw_decode(q[q.find('{"ok"'):])[0]["result"]
            except(ValueError,KeyError,OSError,subprocess.TimeoutExpired):pass
        time.sleep(3*(k+1))
    return None
def walk(m,put,o,before,ask=listing,slow=answers,skip=ignored,only=None,seenfiles={},now=None):
    """🚶️ All folders git or a journal knows, and every folder below them; with `only` just those folders and what is young below them. A file whose size and time were judged before (`seenfiles`) is passed over. Gives also the folders with something written in the last two days. The hub's own tree is asked for the size of a file only when neither a journal nor git's index knows the size the Mac has. The files that may hold an unsent text, the number of files and folders, the silent folders, and whether it went to the end."""
    index=indexed() if ask is listing else {};P=set(put)|set(index);dirs=set()
    for p in P:
        d=os.path.dirname(p)
        while d not in dirs:dirs.add(d);d=os.path.dirname(d)
    cut=lambda d:d.startswith((".git/",".cache/")) or d in(".git",".cache") or "/.cache/" in d+"/" or "/node_modules/" in "/"+d+"/"
    young=(now or time.time())-YOUNG;hot=set();todo=sorted(d for d in (dirs if only is None else only) if not cut(d));seen=set(todo);deeper=set();found=[];raw={};every={};closed=set();mute=MUTE[m]=[];step=1000;files=folders=silent=late=0
    while todo or deeper:
        late=late+1 if slow()>limit(m) else 0
        if late>=PATIENCE and time.time()>=ONCE.get(m,(0,0))[1]:return found,files,folders,silent,False,hot
        if late:time.sleep(40 if ask is listing else 0);continue
        if not todo:
            x=sorted(d for d in deeper if not cut(d));deeper=set();i=skip(x);closed|=i;todo=[d for d in x if d not in i];continue
        part,todo=todo[:step],todo[step:];r=ask(o,m,part)
        if r is None:silent+=len(part);mute+=[(d,"no answer") for d in part];continue
        rest=r.get("rest") or []
        if len(rest)>=len(part):
            if len(part)==1:silent+=1;mute.append((part[0],"left over by the Mac each time"));continue
            todo=part[:len(part)//2]+part[len(part)//2:]+todo;step=max(1,step//2);continue
        folders+=len(part)-len(rest);todo=rest+todo;step=min(1000,step*2);had={w["dir"] for w in r["rows"]}
        for d in part:
            if d not in had and d not in rest:silent+=1;mute.append((d,"no row in the answer"))
        for d in r.get("truncated") or []:silent+=1;mute.append((str(d),"cut off by the Mac"))
        for w in r["rows"]:
            if w.get("error") not in(None,"missing"):silent+=1;mute.append((w["dir"],str(w["error"])))
            for e in w.get("entries",[]):
                p=(w["dir"]+"/" if w["dir"] else "")+e[0]
                fresh=e[3]/1000>=young
                if fresh and (e[1]=="f" or only is None):hot.add(w["dir"])
                if e[1]=="d":
                    if fresh:hot.add(p)
                    if p not in seen and (only is None or fresh):seen.add(p);deeper.add(p)
                elif e[1]=="f":
                    files+=1;every[p]=(e[2],round(e[3]))
                    live=-1
                    if p not in put or e[2] not in put[p][0]:
                        live=index.get(p)
                        if live is None or live!=e[2]:
                            LOOKED[0]+=1
                            try:live=os.lstat(LIVE+p).st_size
                            except OSError:live=None
                    k=perhaps(p,e[2],e[3]/1000,put,live,before)
                    if k and list(seenfiles.get(p,()))!=[e[2],e[3]]:found.append((p,e[2],e[3]/1000,k));raw[p]=[e[2],e[3]]
        if ask is listing:time.sleep(.2)
    RAW[m]=raw;EVERY[m]=every;CLOSED[m]=closed;return found,files,folders,silent,True,hot
def keep(m,found,o,home=HOME,skip=ignored):
    """🔐️ Reads the texts, lets go what a journal carries, keeps the rest. Rows for the record."""
    i=skip([x[0] for x in found]);rows=[];read=[]
    for p,n,at,k in sorted(found):
        if p in i:rows.append((p,"",at,n,"ignored by live's rules"))
        elif KEY.search(p):rows.append((p,"",at,n,"NOT SECURED: name like a key"))
        elif n>MOST:rows.append((p,"",at,n,"NOT SECURED: larger than 1 MiB"+(", live has the same size" if os.path.isfile(LIVE+p) and os.path.getsize(LIVE+p)==n else "")))
        else:read.append((p,n,at,k))
    size={x[0]:x[1] for x in read};got=o.every(m,[x[0] for x in read],lambda p:size[p],o.ask) if read else {}
    sums={p:s for p,s in (got or {}).items() if s and len(s)==64};sent=o.carried(set(sums.values()),where=o.paths_of(sums.items()))
    for p,n,at,k in read:
        s=sums.get(p)
        if s is None:rows.append((p,"",at,n,"gone meanwhile" if got is not None and p in got and got[p] is None else "NOT SECURED: "+str((got or {}).get(p,"no answer"))));continue
        if s in sent:rows.append((p,s,at,n,"in a journal"));continue
        if o.sha(LIVE+p)==s:rows.append((p,s,at,n,"same as live"));continue
        if o.sha(f"{home}g1-{m}/{s}")==s:rows.append((p,s,at,n,"secured before"));continue
        b=base64.b64decode(o.TEXTS[s]) if s in o.TEXTS else None
        if b is None or hashlib.sha256(b).hexdigest()!=s:rows.append((p,s,at,n,"NOT SECURED: text not whole"));continue
        if HELD.search(b):rows.append((p,s,at,n,"NOT SECURED: holds something like a key"));continue
        c=f"{home}g1-{m}/{s}"
        if os.path.isfile(c):os.replace(c,c+".broken")
        ok=o.secure("g1-"+m,p,s,home)
        if ok:open(f"{home}g1-{m}/{s}.path","w",encoding="utf8").write(p+"\n"+time.strftime("%d.%m.%Y %T",time.localtime(at))+"\n")
        rows.append((p,s,at,n,"secured now, "+k if ok else "NOT SECURED: could not be written"))
    return rows
def note(m,rows,facts,record=RECORD,macs=None):
    """📒️ The record of one Mac, and the one file for everybody."""
    os.makedirs(record,exist_ok=True);f=record+"g1-"+m+".tsv";old={}
    if os.path.isfile(f):
        for l in open(f,encoding="utf8"):
            c=l.rstrip("\n").split("\t")
            if len(c)==5:old[c[0],c[1]]=c
    for p,s,at,n,st in rows:
        for k in [k for k in old if k[0]==p and (not k[1] or k[1]==s)]:
            if st=="secured before" and old[k][4].startswith("secured now"):st=old[k][4]
            del old[k]
        if not st.startswith(("in a journal","same as live","gone","ignored")):old[p,s]=[p,s,time.strftime("%d.%m.%Y %T",time.localtime(at)),str(n),st]
    open(f+".new","w",encoding="utf8").write("".join("\t".join(c)+"\n" for _,c in sorted(old.items())));os.replace(f+".new",f)
    L=record+"last.json";d=json.load(open(L)) if os.path.isfile(L) else {"macs":{}};d["about"]="EN: when the texts of each Mac that no journal carries were last looked through WHOLE and copied to the hub; a Mac without `wholeAt` was never looked through whole. DE: wann die Texte jedes Macs, die kein Journal trägt, zuletzt GANZ durchgesehen und auf den Hub kopiert wurden; ohne `wholeAt` nie ganz."
    x=d["macs"].setdefault("g1-"+m,{});now=time.strftime("%d.%m.%Y %T");c=collections.Counter(r[4] for r in rows)
    x.update(lastAt=now,lastLook=facts.get("look"),found=dict(c),kept=sum(1 for v in old.values() if v[4].startswith("secured")),notSecured=dict(collections.Counter(v[4][13:] for v in old.values() if v[4].startswith("NOT"))))
    if facts.get("whole"):x.update(wholeAt=now,files=facts["files"],folders=facts["folders"],wholeStartedMs=facts["startedMs"])
    elif "files" in facts:x["lastBroken"]=f"{now}: {facts['folders']} folders, {facts['silent']} silent"
    d["notAsked"]=(macs or {});open(L+".new","w",encoding="utf8").write(json.dumps(d,ensure_ascii=False,indent=1));os.replace(L+".new",L);return c
def lists(m,t,rows,record=RECORD,most=6):
    """🗂️ After a whole look: names, sizes and times of all files seen (`<mac>.files-<when>.tsv.gz`, the newest six stay), and what is NOT on the hub (`<mac>.not-secured.tsv`): larger than 1 MiB, ignored by live's rules, like a key, or not read, and the ignored folders nobody looked into."""
    f=f"{record}g1-{m}.files-{time.strftime('%Y-%m-%d-%H%M%S',time.localtime(t))}.tsv.gz"
    with gzip.open(f+".new","wt",encoding="utf8",compresslevel=3) as h:
        for p,(n,at) in sorted(EVERY[m].items()):h.write(f"{p}\t{n}\t{at}\n")
    os.replace(f+".new",f)
    for x in sorted(glob.glob(f"{record}g1-{m}.files-*.tsv.gz"))[:-most]:os.unlink(x)
    g=record+"g1-"+m+".not-secured.tsv"
    with open(g+".new","w",encoding="utf8") as h:
        for p,_,at,n,st in rows:
            if st.startswith(("NOT","ignored")):h.write(f"{p}\t{n}\t{time.strftime('%d.%m.%Y %T',time.localtime(at))}\t{st}\n")
        for d,w in MUTE.get(m,[]):h.write(f"{d}/\t\t\tFOLDER NOT SEEN: {w}\n")
        for d in sorted(CLOSED[m]):h.write(f"{d}/\t\t\tfolder ignored by live's rules, not looked into\n")
    os.replace(g+".new",g);return f
def compare(a,b,root=STORE+"origins"):
    """⚖️ Two such lists of one Mac side by side: what vanished, what has another size, what only another time, what is new. What the journals brought is set aside: a file that now has the size of the LAST text of its path, or is gone and the last word on it is a delete. A text sent within the hour before the second look counts as brought too, even if a newer one is under way already, and so does an earlier text that the hub has as well. Apart stands a file that went back to the size of an EARLIER text, and last what no journal explains. By sizes only: a changed text of the same size shows as "only another time"."""
    R=[]
    for f in(a,b):
        with gzip.open(f,"rt",encoding="utf8") as h:R.append({c[0]:(int(c[1]),c[2]) for c in(l.rstrip("\n").split("\t") for l in h)})
    A,B=R;K={"vanished":[p for p in A if p not in B],"other size":[p for p in A if p in B and A[p][0]!=B[p][0]],"only another time":[p for p in A if p in B and A[p][0]==B[p][0] and A[p][1]!=B[p][1]],"new":[p for p in B if p not in A]};want={p for v in K.values() for p in v};last={};sizes=collections.defaultdict(dict);begun=time.mktime(time.strptime(re.search(r"files-([\d-]+)\.tsv",b).group(1),"%Y-%m-%d-%H%M%S"))
    for f in glob.glob(root+"/*/segments/*.jsonl"):
        if "/._" in f:continue
        with open(f,encoding="utf8",errors="replace") as h:
            for l in h:
                try:d=json.loads(l)
                except ValueError:continue
                p=d.get("path")
                if p not in want:continue
                if d.get("operation")=="put":sizes[p][d.get("bytes")]=max(sizes[p].get(d.get("bytes"),0),int(d["hlc"][:13])/1000)
                if d.get("hlc","")>last.get(p,("",))[0]:last[p]=(d["hlc"],d.get("operation"),d.get("bytes"))
    def why(k,p):
        o=last.get(p)
        if k=="vanished":return "brought by a journal" if o and o[1]!="put" else "NOT explained"
        if o and o[1]=="put" and o[2]==B[p][0]:return "brought by a journal"
        if sizes[p].get(B[p][0],0)>=begun-3600:return "brought by a journal"
        if B[p][0] in sizes[p] and os.path.isfile(LIVE+p) and os.path.getsize(LIVE+p)==B[p][0]:return "brought by a journal"
        return "back to an EARLIER text" if B[p][0] in sizes[p] else "NOT explained"
    W=("brought by a journal","back to an EARLIER text","NOT explained");out={k:{w:[] for w in W} for k in K}
    for k,v in K.items():
        for p in sorted(v):out[k][why(k,p)].append(p)
    return {"files before":len(A),"files after":len(B)},out
def conflicts(file=RECORD+"conflicts-published.jsonl",root=STORE,since=(2026,12,20)):
    """⚔️ Appends what is new in the conflict lists the Macs publish themselves (`origins/<mac>/conflicts.json`): one row for each text that lost, with `seenAtMs` and whether it lies in the store. No Mac is asked. Gives the number of new rows, those whose text is not in the store, and the age in hours of each list."""
    key=lambda c:(c["mac"],c["path"],c.get("loserSha256"),c.get("winnerHlc"),c.get("atMs"));had=set();new=[];age={};first=time.mktime(since+(0,0,0,0,0,-1))*1000;os.makedirs(os.path.dirname(file),exist_ok=True)
    if os.path.isfile(file):
        with open(file,encoding="utf8") as h:had={key(json.loads(l)) for l in h}
    for f in sorted(glob.glob(root+"origins/g1-*/conflicts.json")):
        m=f.split("/")[-2]
        try:rows=json.load(open(f,encoding="utf8"))["conflicts"]
        except(OSError,ValueError,KeyError):age[m]=None;continue
        age[m]=round((time.time()-os.path.getmtime(f))/3600,1)
        for c in rows:
            c={"mac":m,**c};x=c.get("loserSha256") or ""
            if c.get("atMs",0)<first or key(c) in had:continue
            had.add(key(c));new.append({**c,"loserInStore":os.path.isfile(f"{root}blobs/{x[:2]}/{x}"),"seenAtMs":round(time.time()*1000)})
    with open(file,"a",encoding="utf8") as h:h.write("".join(json.dumps(c,ensure_ascii=False)+"\n" for c in new))
    return len(new),[c for c in new if not c["loserInStore"]],age
def settle(o,names,record=RECORD):
    """📮️ Marks in the records what a journal has carried since it was secured ("sent since, …"), so that the lists name only what is still unsent. The copies stay. Gives the number for each Mac."""
    rows={}
    for m in names:
        f=record+"g1-"+m+".tsv"
        if os.path.isfile(f):rows[m]=[l.rstrip("\n").split("\t") for l in open(f,encoding="utf8")]
    C={(c[0],c[1]) for R in rows.values() for c in R if c[4].startswith("secured")};sent=o.carried({x for _,x in C},where=o.paths_of(C));n={}
    for m,R in rows.items():
        n[m]=0
        for c in R:
            if c[4].startswith("secured") and c[1] in sent:c[4]="sent since, "+c[4];n[m]+=1
        if n[m]:f=record+"g1-"+m+".tsv";open(f+".new","w",encoding="utf8").write("".join("\t".join(c)+"\n" for c in R));os.replace(f+".new",f)
    return n
def state(m,value=None,record=RECORD):
    """🧠️ What is kept between two looks at one Mac: the folders with young work, and size and time of every file judged."""
    f=record+"g1-"+m+".state.json"
    if value is None:return json.load(open(f,encoding="utf8")) if os.path.isfile(f) else {"hot":[],"seen":{}}
    os.makedirs(record,exist_ok=True);open(f+".new","w",encoding="utf8").write(json.dumps(value,ensure_ascii=False));os.replace(f+".new",f)
def look(m,put,o,whole):
    """👁️ One look at one Mac, whole or only where somebody has worked; gives back whether it came to the end."""
    t=time.time();old=state(m);found,files,folders,silent,end,hot=walk(m,put,o,None,only=None if whole else old["hot"],seenfiles=old["seen"])
    print(time.strftime("%T"),m,"whole" if whole else "young folders","files",files,"folders",folders,"silent",silent,"to the end" if end else "STOPPED: the store answers too slowly","| asked the hub's tree",LOOKED[0],"times | to read",len(found),dict(collections.Counter(x[3] for x in found)),flush=True)
    rows=keep(m,found,o);good=end and not silent;f={"look":("whole" if whole else "young folders")+("" if good else ", not to the end")}
    if whole:f.update(whole=good,files=files,folders=folders,silent=silent,startedMs=round(t*1000))
    if whole and end:print(time.strftime("%T"),m,"all files listed in",lists(m,t,rows),flush=True)
    c=note(m,rows,f,macs=o.macs.left_out());seen=old["seen"];seen.update({r[0]:RAW[m][r[0]] for r in rows if r[0] in RAW.get(m,{}) and not r[4].startswith(("NOT SECURED: no answer","NOT SECURED: error","NOT SECURED: text","NOT SECURED: could"))})
    state(m,{"hot":sorted(hot if whole and good else set(old["hot"])|hot),"seen":seen});n=settle(o,[m]).get(m,0);print(time.strftime("%T"),m,dict(c),"| sent since",n,"|",round(time.time()-t),"s",flush=True);return end
def main(a):
    if a[0]=="compare":
        n,d=compare(a[1],a[2]);print(n,{k:{x:len(y) for x,y in v.items()} for k,v in d.items()})
        for k,v in d.items():
            for w in("back to an EARLIER text","NOT explained"):[print(f"  {k}, {w}: {p}") for p in v[w][:int(a[3]) if len(a)>3 else 60]]
        return 0
    if a[0]=="conflicts":
        n,lost,age=conflicts();print(time.strftime("%T"),"new conflict rows",n,"| text not in the store",len(lost),"| lists older than a day:",{m:h for m,h in age.items() if h is None or h>24},flush=True);return 0
    o=own()
    if a[0]=="settle":print(time.strftime("%T"),"sent since they were secured:",settle(o,a[1:] or sorted(os.path.basename(f)[3:6] for f in glob.glob(RECORD+"g1-m??.tsv"))),flush=True);return 0
    if a[0]=="list":
        m,found=a[1],[(p,n,t,"new") for t,n,p in json.load(open(a[2],encoding="utf8"))];print(time.strftime("%T"),m,dict(note(m,keep(m,found,o),{"look":"from a list: "+os.path.basename(a[2])},macs=o.macs.left_out())),flush=True);return 0
    for x in [x for x in a if x.startswith("--once=")]:
        m,bound,clock=x[7:].split(",");h,n=clock.split(":");d=time.localtime();ONCE[m]=(float(bound),time.mktime((d.tm_year,d.tm_mon,d.tm_mday,int(h),int(n),0,0,0,-1)));a.remove(x)
    if a[0] in("look","round"):
        put=journals()
        for m in a[1:] or o.macs.asked():
            if a[0]=="round" and not state(m)["hot"]:print(time.strftime("%T"),m,"NOT LOOKED AT: never looked through whole",flush=True);continue
            look(m,put,o,a[0]=="look")
        return 0
    end=time.time()+float(a[1])*3600
    while time.time()<end:
        t=time.time();main(["conflicts"]);put=journals();M=o.macs.asked();L=json.load(open(RECORD+"last.json"))["macs"];night=time.localtime().tm_hour in(1,2,3,4,5);print(time.strftime("%d.%m. %T"),"ROUND",o.macs.said(),flush=True)
        for m in M:
            last=L.get("g1-"+m,{}).get("wholeStartedMs",0)/1000;never=not state(m)["hot"]
            if night and time.time()-last>20*3600:look(m,put,o,True)
            elif never:print(time.strftime("%T"),m,"NOT LOOKED AT: never looked through whole, that comes at night",flush=True)
            else:look(m,put,o,False)
        time.sleep(max(60,3600-(time.time()-t)))
    return 0
def test():
    import tempfile,types
    assert perhaps("a",5,9e9,{},None)=="new" and perhaps("a",5,0,{"a":[{5},100]},5) is None and perhaps("a",6,0,{"a":[{5},100]},5)=="changed" and perhaps("a",5,SINCE+1e6,{"a":[{5},SINCE]},5)=="changed" and perhaps("a",5,SINCE+100,{"a":[{5},SINCE]},5) is None and perhaps("a",7,0,{},7) is None
    with tempfile.TemporaryDirectory() as d:
        h=lambda b:hashlib.sha256(b).hexdigest();X={"n/new.md":b"mine","n/sent.md":b"sent","n/.env":b"K=1","n/k.txt":b"ghp_"+b"a"*36,"n/big.bin":b"","n/gen/x.o":b"o"};o=types.SimpleNamespace(TEXTS={},S=d+"/",asked=[]);R=own();R.TEXTS.clear();o.sha=R.sha;o.paths_of=R.paths_of;o.carried=lambda s,where:{h(b"sent")}&set(s)&set(where);o.ask=None
        def every(m,P,size,one):
            o.asked+=P
            for p in P:R.TEXTS[h(X[p])]=base64.b64encode(X[p])
            return {p:h(X[p]) for p in P}
        o.every=every;o.TEXTS=R.TEXTS;o.secure=R.secure;E={"":[["n","d",0,0],["old.rs","f",5,0]],"n":[["new.md","f",4,9e12],["sent.md","f",4,9e12],[".env","f",3,9e12],["k.txt","f",40,9e12],["big.bin","f",MOST+1,9e12],["gen","d",0,0]],"n/gen":[["x.o","f",1,9e12]]};skip=lambda P:{p for p in P if "/gen" in p}
        ask=lambda o,m,D:{"rows":[{"dir":x,"entries":E.get(x,[])} for x in D],"rest":[]};f=walk("m99",{"old.rs":[{5},0]},o,None,ask,lambda:0,skip);assert f[1:5]==(6,2,0,True) and f[5]=={"n"} and {x[0] for x in f[0]}=={"n/"+x for x in("new.md","sent.md",".env","k.txt","big.bin")},f
        assert walk("m99",{"old.rs":[{5},0]},o,None,ask,lambda:1,skip)[4] is False;w=iter([1]*20+[.22]*9);assert walk("m99",{"old.rs":[{5},0]},o,None,ask,lambda:next(w,0),skip)[4] and walk("m10",{"old.rs":[{5},0]},o,None,ask,lambda:.22,skip)[4] is False and walk("m99",{"old.rs":[{5},0]},o,None,ask,lambda:.22,skip)[4]
        E["n"]+=[["old","d",0,0],["young","d",0,9e12]];E["n/old"]=[["q.md","f",4,9e12]];E["n/young"]=[["w.md","f",4,9e12]];j=lambda s:{x[0] for x in walk("m99",{"old.rs":[{5},0]},o,None,ask,lambda:0,skip,only=["n"],seenfiles=s)[0]};assert "n/young/w.md" in j({}) and "n/old/q.md" not in j({}) and "n/new.md" in j({"n/new.md":[4,8e12]}) and "n/new.md" not in j({"n/new.md":[4,9e12]});E["n"]=E["n"][:-2]
        os.makedirs(d+"/rec");EVERY["m99"]={"a":(1,5),"b":(2,5),"c":(3,5),"gone.md":(4,5),"gone2.md":(4,5)};CLOSED["m99"]={"n/gen"};A=lists("m99",1e9,[("n/big.bin","",5,9,"NOT SECURED: larger than 1 MiB"),("n/x.o","",5,1,"ignored by live's rules"),("a","h",5,1,"in a journal")],d+"/rec/");t=open(d+"/rec/g1-m99.not-secured.tsv").read();assert "big.bin" in t and "x.o" in t and "n/gen/" in t and "a\th" not in t and t.count("\n")==3
        EVERY["m99"]={"a":(1,5),"b":(9,6),"c":(3,7),"d":(1,1),"e":(7,7),"f":(5,5)};B=lists("m99",1e9+9000,[],d+"/rec/");os.makedirs(d+"/o/g1-m98/segments");open(d+"/o/g1-m98/segments/1.jsonl","w").write("".join(json.dumps({"hlc":f"{t}-0-x","operation":q,"path":p,"bytes":n})+"\n" for t,p,q,n in((1000000000001,"gone.md","put",4),(1000000000002,"gone.md","delete",None),(1000000000001,"gone2.md","put",4),(1000000000001,"b","put",2),(1000000000003,"b","put",9),(1000000000001,"c","put",3),(1000000000001,"e","put",7),(1000000000002,"e","put",8),(1000008000000,"f","put",5),(1000009100000,"f","put",6))));n,c=compare(A,B,d+"/o")
        assert n=={"files before":5,"files after":6} and c["new"]["brought by a journal"]==["f"] and c["vanished"]=={"brought by a journal":["gone.md"],"back to an EARLIER text":[],"NOT explained":["gone2.md"]} and c["other size"]["brought by a journal"]==["b"] and c["only another time"]["brought by a journal"]==["c"] and c["new"]["NOT explained"]==["d"] and c["new"]["back to an EARLIER text"]==["e"],c
        state("m99",{"hot":["n"],"seen":{"a":[1,2]}},d+"/rec/");assert state("m99",record=d+"/rec/")["hot"]==["n"] and state("m98",record=d+"/rec/")=={"hot":[],"seen":{}}
        r=keep("m99",f[0],o,d+"/",skip);s={x[0]:x[4] for x in r};assert s=={"n/new.md":"secured now, new","n/sent.md":"in a journal","n/.env":"NOT SECURED: name like a key","n/k.txt":"NOT SECURED: holds something like a key","n/big.bin":"NOT SECURED: larger than 1 MiB"},s
        assert "n/.env" not in o.asked and "n/big.bin" not in o.asked and open(d+"/g1-m99/"+h(b"mine"),"rb").read()==b"mine" and len(os.listdir(d+"/g1-m99"))==2
        note("m99",r,{"look":"whole","whole":True,"files":6,"folders":2,"silent":0,"startedMs":1},d+"/rec/",{"m05":"silent for 9 h"});j=json.load(open(d+"/rec/last.json"));x=j["macs"]["g1-m99"];assert x["kept"]==1 and sum(x["notSecured"].values())==3 and x["wholeAt"] and j["notAsked"]["m05"]
        r=keep("m99",f[0],o,d+"/",skip);assert {x[0]:x[4] for x in r}["n/new.md"]=="secured before";note("m99",r,{"look":"not whole","whole":False,"files":1,"folders":1,"silent":1,"startedMs":2},d+"/rec/");y=json.load(open(d+"/rec/last.json"))["macs"]["g1-m99"];assert y["kept"]==1 and y["wholeAt"]==x["wholeAt"] and y["lastBroken"] and "secured now" in open(d+"/rec/g1-m99.tsv").read()
        open(d+"/rec/g1-m96.tsv","w").write("a\t"+h(b"sent")+"\t01.01.2027 10:00:00\t4\tsecured now, new\nb\t"+h(b"mine")+"\t01.01.2027 10:00:00\t4\tsecured before\n");assert settle(o,["m96"],d+"/rec/")=={"m96":1} and [l.split("\t")[4] for l in open(d+"/rec/g1-m96.tsv").read().split("\n")[:2]]==["sent since, secured now, new","secured before"] and settle(o,["m96"],d+"/rec/")=={"m96":0}
        os.makedirs(d+"/v1/origins/g1-m97");os.makedirs(d+"/v1/blobs/ab");open(d+"/v1/blobs/ab/ab1","w").close();W=lambda C:json.dump({"conflicts":C},open(d+"/v1/origins/g1-m97/conflicts.json","w"));A={"path":"a","loserSha256":"ab1","winnerHlc":"1","atMs":9e12};W([A,{**A,"atMs":1}]);f=d+"/c/list.jsonl";assert conflicts(f,d+"/v1/")[:2]==(1,[]);W([A,{**A,"path":"b","loserSha256":"cd2"}]);n,lost,_=conflicts(f,d+"/v1/");assert n==1 and lost[0]["path"]=="b" and conflicts(f,d+"/v1/")[0]==0 and sum(1 for _ in open(f))==2
        n=[0]
        def part(o,m,D):n[0]+=1;k=max(1,len(D)//3);return {"rows":[{"dir":x,"entries":E.get(x,[])} for x in D[:k]],"rest":D[k:]}
        f=walk("m99",{"old.rs":[{5},0],"n/q":[{1},0]},o,None,part,lambda:0,skip);assert f[3]==0 and {x[0] for x in f[0]}>={"n/new.md","n/big.bin"} and n[0]>1,f
        f=walk("m99",{"n/q":[{1},0]},o,None,lambda o,m,D:{"rows":[],"rest":list(D)},lambda:0,skip);assert f[3]==2 and {w for _,w in MUTE["m99"]}=={"left over by the Mac each time"},(f,MUTE)
        for a,w in(({"rows":[{"dir":"","entries":[]},{"dir":"n","error":"unreadable"}]},"unreadable"),({"rows":[{"dir":"","entries":[]}]},"no row in the answer"),({"rows":[{"dir":"","entries":[]},{"dir":"n","entries":[]}],"truncated":["n"]},"cut off by the Mac")):
            f=walk("m99",{"n/q":[{1},0]},o,None,lambda o,m,D,a=a:a,lambda:0,skip);assert f[3]==1 and MUTE["m99"]==[("n",w)],(w,f,MUTE)
        f=walk("m99",{"n/q":[{1},0]},o,None,lambda o,m,D:{"rows":[{"dir":"","entries":[]},{"dir":"n","error":"missing"}]},lambda:0,skip);assert f[3]==0
        open(d+"/g1-m99/"+h(b"mine"),"wb").write(b"broken");assert {x[0]:x[4] for x in keep("m99",[("n/new.md",4,9e9,"new")],o,d+"/",skip)}["n/new.md"].startswith("secured now") and open(d+"/g1-m99/"+h(b"mine"),"rb").read()==b"mine"
    print("all good")
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["test"] else main(sys.argv[1:]))

#!/usr/bin/env python3
"""🧍️ own-texts.py <stage>: before a landing, which receiving machine holds a text of its own of a file the stage changes, adds or deletes. An incoming text takes the place of such a text and sets it aside (162 files on three machines on 31 December). Every receiver is asked afresh (mesh verb `read`, one question at a time per machine). Own is a text that is neither live's nor the stage's and that no journal ever carried. Machines that are not asked or do not answer are judged by the hub's list `unsent-by-path.json`: a hit stops, no hit is NOT KNOWN since the time of the copy, never clean. Exit 0: nobody has one; 3: a machine has one, it is named; 5: a file on a machine is not known, whatever the reason says (not 4, which apply-stage.py lets pass); only `"ownTextsUnaskedAllowed"` passes it. An own text passes with `"ownTextsReason"` in the stage's stage.json, which is printed; for the readiness program and all below `🔁️replica/` only with `"ownTextsAskedWorkerReadiness"` as well. `"ownTextsAllowed"`, a list of sums, binds the reason to the texts that were read. Each one found now is secured below ~/.local/share/semio/own-texts-secured/<machine>/<sum> with its path beside it; nothing else is changed. | --test"""
import base64,concurrent.futures as cf,fcntl,glob,hashlib,json,os,re,subprocess,sys,tempfile,time
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");STORE="/Users/Shared/semio-store/v1/origins"
SUM=re.compile(rb"(?<![0-9a-f])[0-9a-f]{64}(?![0-9a-f])");SILENT=set();TEXTS={}
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import macs
ALL=macs.asked()
def sha(p):
    try:return hashlib.sha256(open(p,"rb").read()).hexdigest()
    except OSError:return None
def answer(text):
    """📨️ The rows of a `read` answer: path to checksum, None where the machine has no such file, a word where it says something else."""
    d=json.JSONDecoder()
    for k,c in enumerate(text):
        if c!="{":continue
        try:x=d.raw_decode(text[k:])[0]
        except ValueError:continue
        x=x.get("result",x) if isinstance(x,dict) else {}
        if isinstance(x,dict) and "rows" in x:
            TEXTS.update({r["sha256"]:r["base64"] for r in x["rows"] if r.get("base64") and "sha256" in r});return {r["path"]:r["sha256"] if "sha256" in r else None if r.get("error")=="missing" else "error "+str(r.get("error")) for r in x["rows"]}
    return None
def pieces(paths,size,most=2_000_000,count=40):
    """✂️ The paths in questions whose answers stay small: the mesh cuts an answer at about 4 MB without a word about the rows it left out (live-is-whole, 1 January, 02:34: 13 rows of 30)."""
    out=[];full=0
    for p in paths:
        n=size(p)*4//3+300
        if not out or full+n>most or len(out[-1])>=count:out.append([]);full=0
        out[-1].append(p);full+=n
    return out
def listed(m,folder):
    """🗂️ The names in a folder of this Mac, None when the folder is not there, an empty word when it does not say so wholly."""
    try:r=subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--input=-","--json","--language=en"],input=json.dumps({"dirs":[folder]},ensure_ascii=False).encode(),capture_output=True,timeout=60,cwd=L).stdout.decode(errors="replace")
    except subprocess.TimeoutExpired:return ""
    k=r.find("{")
    try:x=json.JSONDecoder().raw_decode(r[k:])[0]["result"] if k>=0 else {}
    except(ValueError,KeyError,TypeError):return ""
    w=(x.get("rows") or [{}])[0]
    if x.get("truncated") or x.get("rest"):return ""
    return None if w.get("error")=="missing" else {e[0] for e in w["entries"]} if isinstance(w.get("entries"),list) else ""
def gone(m,path,look=None):
    """👻️ Whether a file that a Mac calls "refused" is simply not there: an older mesh (g1-m03) says so where the present one says "missing" (1 January 2027, 16:20). Believed only when its folder, or the nearest one above that is there, is listed wholly and does not name it."""
    look=look or listed;part=path
    while part:
        d,n=os.path.split(part);a=look(m,d)
        if a=="":return False
        if a is not None:return n not in a
        part=d
    return False
def every(m,paths,size,one,absent=None):
    """🔁️ The rows of all pieces; a path without a row is asked for again alone. None when the machine answered nothing at all; a path that still has no row stays out and is no clean answer."""
    rows={};heard=False
    for q in pieces(paths,size):
        a=one(m,q)
        if a is not None:heard=True;rows.update({p:a[p] for p in q if p in a})
        elif not heard:return None
    for p in [p for p in paths if p not in rows]:rows.update({k:v for k,v in (one(m,[p]) or {}).items() if k==p})
    for p,v in rows.items():
        if v=="error refused" and (absent or gone)(m,p):rows[p]=None
    return rows if heard else None
def unheard(fresh,paths):
    """⏳️ The Macs that gave no answer, or left out a path: each is asked once more, alone (coordinating session, 2 January 2027, 05:55: one late answer had sent a whole landing back to its start)."""
    return [m for m,r in fresh.items() if r is None or any(p not in r for p in paths)]
def ask(m,paths):
    with open(S+f"mesh-one-{m}.lock","w") as h:
        fcntl.flock(h,fcntl.LOCK_EX)
        try:r=subprocess.run(["repo","fleet","mesh","call","g1-"+m,"read","--input=-","--json","--language=en"],input=json.dumps({"paths":paths},ensure_ascii=False).encode(),capture_output=True,timeout=120,cwd=L)
        except subprocess.TimeoutExpired:return None
    return answer(r.stdout.decode(errors="replace"))
def scanned(want,files,where={}):
    """🔦️ Which of these sums (bytes) stand in the journals, each read from its given place on; `files`: (path, offset). A journal that cannot be read is an error, never a silent no."""
    left=set(want);got=set()
    for f,at in files:
        if not left:break
        with open(f,"rb") as h:h.seek(max(0,at-4096));b=h.read()
        hit={x for x in ({x for x in left if x in b} if len(left)<=64 else left&set(SUM.findall(b))) if outside(x,b,where.get(x,()))};got|=hit;left-=hit
    return got
def outside(x,b,own=()):
    """🗂️ Whether one of the journal lines that name this sum is of a file outside the tickets: a copy somebody kept in a ticket folder is no sending of the text itself (2 January 2027, 08:21: copies of g1-m05's unsent texts made them look sent). A file that itself lies in a ticket folder is different: a line with its own path (`own`) is its sending (worker-readiness, 2 January 2027, 09:46)."""
    i=b.find(x)
    while i>=0:
        l=b[b.rfind(b"\n",0,i)+1:(b.find(b"\n",i)+1 or len(b)+1)-1]
        try:p=json.loads(l).get("path","")
        except ValueError:p="🎫"
        if "🎫" not in p or p in own:return True
        i=b.find(x,i+1)
    return False
BOOK=S+"fast-landings/carried-book.json"
def paths_of(pairs):
    """🧷️ (path, sum) pairs as the `where` of `carried`."""
    out={}
    for p,x in pairs:out.setdefault(x,set()).add(p)
    return out
def carried(shas,root=STORE,book=None,where=None):
    """📜️ Which of these texts a journal carried for any path. Journals only grow, so a sum once found stays found, and for one not found the book keeps how far each journal was read: the next question reads only what came since (2 January 2027, 05:58: every look had read all journals twice, 40 s on a busy disk). A journal that became shorter is read from its start. `where`: a sum to the paths it is asked for; sums asked for a file in a ticket folder are looked up by that path, whole and past the book, which knows sums alone."""
    book=(BOOK if root==STORE else None) if book is None else book;want={x.encode() for x in shas}
    here={x.encode():{p for p in ps if "🎫" in p} for x,ps in (where or {}).items()};here={x:ps for x,ps in here.items() if ps and x in want}
    if here:return {x.decode() for x in scanned(set(here),[(f,0) for f in glob.glob(root+"/*/segments/*.jsonl") if "/._" not in f],here)}|carried({x.decode() for x in want-set(here)},root,book)
    if not want:return set()
    files=[f for f in glob.glob(root+"/*/segments/*.jsonl") if "/._" not in f];size={f:os.path.getsize(f) for f in files}
    try:b=json.load(open(book,encoding="utf8")) if book else {}
    except(OSError,ValueError):b={}
    yes=set(b.get("yes",[]));no=b.get("no",{});marks=b.get("marks",{});got={x for x in want if x.decode() in yes};groups={}
    for x in want-got:groups.setdefault(no.get(x.decode()) if no.get(x.decode()) in marks else None,set()).add(x)
    for k,g in groups.items():
        m=marks.get(k,{});got|=scanned(g,[(f,m.get(f,0) if m.get(f,0)<=size[f] else 0) for f in files if not(f in m and m[f]==size[f])])
    if book:
        k=str(time.time_ns());marks[k]=size;no.update({x.decode():k for x in want-got});no={x:v for x,v in no.items() if x.encode() not in got};yes|={x.decode() for x in got};used=set(no.values())
        for v in sorted(used)[:-12]:no={x:w for x,w in no.items() if w!=v}
        marks={v:marks[v] for v in set(no.values()) if v in marks};t=book+f".{os.getpid()}";json.dump({"yes":sorted(yes),"no":no,"marks":marks},open(t,"w",encoding="utf8"),ensure_ascii=False);os.replace(t,book)
    return {x.decode() for x in got}
def secure(m,p,x,home=S+"own-texts-secured/"):
    """🔐️ Keeps the text of a machine on the hub, checked by its sum. Gives back whether it lies there."""
    if x in TEXTS and not os.path.isfile(f"{home}{m}/{x}"):
        b=base64.b64decode(TEXTS[x])
        if hashlib.sha256(b).hexdigest()==x:
            os.makedirs(home+m,exist_ok=True);open(f"{home}{m}/{x}.path","w",encoding="utf8").write(p+"\n");open(f"{home}{m}/{x}.new","wb").write(b);os.replace(f"{home}{m}/{x}.new",f"{home}{m}/{x}")
    return sha(f"{home}{m}/{x}")==x
def judge(fresh,mine,sent,listed,copied,now):
    """⚖️ fresh: machine to answer or None; mine: path to the texts that are no loss (live's and the stage's)."""
    own=[];unknown=[]
    for m,rows in fresh.items():
        hits=[(p,r) for p in mine for r in listed.get(p,[]) if r["machine"]=="g1-"+m and r["sha256"] not in mine[p]]
        for p in mine:
            s=(rows or {}).get(p,"not asked")
            if s is None or s in mine[p] or s in sent:continue
            if rows is not None and len(s)!=64:unknown.append((m,p,None));continue
            if len(s)==64:own.append((m,p,s,"asked now"))
            else:
                old=[r for q,r in hits if q==p]
                if old:own.append((m,p,old[0]["sha256"],"by the list"))
                else:unknown.append((m,p,copied.get("g1-"+m)))
    return own,unknown
STANDING={"m12"}
def standing(own,now,root=STORE,marks=L+".cache/f/sidecars/build-scheduler.drain.json",keep=secure):
    """🤝️ The standing word of the coordinating session (31 December, 14:45 and 15:08): a stage may land over own texts that lie only on g1-m12 (the one machine whose sync is switched off on purpose; g1-m02, m08 and m22 only report no finished round: worker-readiness, 31 December, 17:50), are secured, while that machine reports its sync as off (not older than three minutes) and is closed for jobs. Gives back what is missing for it, nothing when it holds."""
    why=[]
    try:closed={r["origin"] for r in json.load(open(marks,encoding="utf8"))["rows"] if r.get("untilMs",0)/1000>now}
    except (OSError,ValueError,KeyError):closed=set()
    for m in sorted({m for m,*_ in own}):
        if m not in STANDING:why.append(f"g1-{m} is not covered");continue
        try:a=json.load(open(f"{root}/g1-{m}/attest.json",encoding="utf8"))
        except (OSError,ValueError):a={}
        if a.get("sync") is not False or now-a.get("wallMs",0)/1000>180:why.append(f"g1-{m} does not report its sync as off now")
        if "g1-"+m not in closed:why.append(f"g1-{m} is not closed for jobs")
    return why+[f"g1-{m}: {p[-60:]} is not secured" for m,p,x,_ in own if not keep("g1-"+m,p,x)]
def unread(own,allowed):
    """📖️ Own texts that nobody has read yet: with `ownTextsAllowed` (beginnings of sums) in the stage.json its reason holds for exactly these texts, a text changed since then stops again."""
    return [] if allowed is None else [(m,p,x) for m,p,x,_ in own if not any(x.startswith(a) for a in allowed)]
def unasked(unknown,allowed):
    """🕳️ Files of a machine nobody could read: only a yes that names them passes, `"ownTextsUnaskedAllowed":["g1-m05","g1-m11:Cargo.lock"]` (a machine, or a machine and the end of a path), never a general reason."""
    return [(m,p) for m,p,_ in unknown if not any(a=="g1-"+m or (a.startswith(f"g1-{m}:") and p.endswith(a.split(":",1)[1]) and a.split(":",1)[1]) for a in allowed or ())]
def careful(p):
    """🛑️ Files where a text of a machine's own is never passed by a general reason: the first decides whether a machine is ready, the others whether a silent one begins to send (worker-readiness, 31 December, 14:47)."""
    q=p.replace("\ufe0f","");return q.endswith("🚦ready/🟦.ts") or "/🔁replica/" in q
RESTING=os.path.join(os.path.dirname(os.path.abspath(__file__)),"resting-own-texts.jsonl")
def resting(own,keep,asleep,note=RESTING,stage="",now=None,answered=""):
    """😴️ Own texts on machines whose sync is switched off at this moment, by the machine's own answer (sync_off.py), and secured: nothing arrives there, so no landing replaces them (coordinating session, 1 January 2027, 07:04). They are written down once each, with their path, to be joined before that sync runs again. Everything else is given back and stops as before: a machine that runs or does not say, a text that is not secured, a file worker-readiness has to be asked about, unless its answer in `ownTextsAskedWorkerReadiness` names exactly this text by twelve signs of its sum (2 January 2027)."""
    says={m:asleep(m) is True for m in {m for m,*_ in own}};calm=[o for o in own if says[o[0]] and (not careful(o[1]) or o[2][:12] in answered) and keep("g1-"+o[0],o[1],o[2])]
    try:known={tuple(json.loads(l)[k] for k in("machine","path","sha256")) for l in open(note,encoding="utf8") if l.strip()}
    except OSError:known=set()
    with open(note,"a",encoding="utf8") as f:
        for m,p,x,_ in calm:
            if("g1-"+m,p,x) not in known:known.add(("g1-"+m,p,x));f.write(json.dumps({"machine":"g1-"+m,"path":p,"sha256":x,"stage":stage,"atMs":int((now or time.time())*1000)},ensure_ascii=False)+"\n")
    return calm,[o for o in own if o not in calm]
def twice_new(own,bases):
    """👯️ Files the stage brings as NEW while a running machine has a text of its own there: without a common earlier version the sync of a sending machine replaces that text whole, and nobody sees it (change-sets, real texts, 1 January 2027, 10:02). No secured copy lets such a landing pass, and no yes but the one of `named_one_by_one`."""
    return [(m,p,x) for m,p,x,*_ in own if p in bases and bases[p] is None]
def named_one_by_one(both,d,kept,now):
    """🔏️ The one exception, for a few files live cannot do without (coordinating session, 1 January 2027, 10:43). `replacesOwnNewTexts` in the stage.json: `whose` (the coordinating session's yes, beginning with its name), `atMs` of that yes, not older than two hours, `reason`, and at most eight `texts`, each with `machine`, `path`, the whole `sha256` of the text that is replaced and `told`, the entry by which its author knows. A text passes only when exactly this sum lies on that Mac at this minute and the hub keeps it. Gives (what passes, what still stops, what is wrong with the yes)."""
    y=d.get("replacesOwnNewTexts")
    if not y:return [],list(both),[]
    bad=[]
    if not isinstance(y,dict):return [],list(both),["it is not a record"]
    rows=y.get("texts") or [];at=y.get("atMs")
    if not str(y.get("whose") or "").startswith("coordinating session"):bad.append("the yes is not the coordinating session's")
    if type(at) not in(int,float) or not 0<=now*1000-at<=7_200_000:bad.append("the yes is older than two hours, or has no time")
    if len(str(y.get("reason") or ""))<30:bad.append("no reason")
    if not 0<len(rows)<=8:bad.append("one to eight texts can be named")
    bad+=[f"not named whole: {str(r.get('path'))[-60:]}" for r in rows if not(r.get("machine") and r.get("path") and re.fullmatch(r"[0-9a-f]{64}",str(r.get("sha256"))) and str(r.get("told") or "").strip())]
    if bad:return [],list(both),bad
    names={(r["machine"].removeprefix("g1-"),r["path"],r["sha256"]) for r in rows};passed=[b for b in both if tuple(b) in names and kept("g1-"+b[0],b[1],b[2])]
    return passed,[b for b in both if b not in passed],[]
def strangers(own,d):
    """🕵️ For a stage that names one by one what it replaces: every other own text on a Mac that is not off, whether the file is new or changed. Without such a list nothing."""
    y=d.get("replacesOwnNewTexts");rows=y.get("texts") or [] if isinstance(y,dict) else []
    if not y:return []
    names={(str(r.get("machine")).removeprefix("g1-"),r.get("path"),r.get("sha256")) for r in rows};return [(m,p,x) for m,p,x,*_ in own if (m,p,x) not in names]
def reader():
    """🤲️ The rule for own texts that were read and joined into the stage, read-and-joined.py."""
    import importlib.util
    s=importlib.util.spec_from_file_location("read_and_joined",os.path.join(os.path.dirname(os.path.abspath(__file__)),"read-and-joined.py"));r=importlib.util.module_from_spec(s);s.loader.exec_module(r);return r
def asleep(m):
    """⏻️ Asks the machine itself whether its sync is off. One that has to answer (`must-answer.txt`) never counts as asleep, also when it says off: somebody works there, and its own texts go on stopping a landing (g1-m21 since 1 January 2027, 22:31)."""
    if m in macs.must():return False
    import importlib.util
    s=importlib.util.spec_from_file_location("sync_off",os.path.join(os.path.dirname(os.path.abspath(__file__)),"sync_off.py"));o=importlib.util.module_from_spec(s);s.loader.exec_module(o);return o.rests([m])[m] if m in macs.OFF else o.off(m)
INDEX=S+"fast-landings/secured-index-"
def names_kept(d,index=None):
    """🗃️ Sum to path of every secured text in this folder. The index spares opening thousands of small files at each look; only what is new is read, what is gone falls out."""
    try:old=json.load(open(index,encoding="utf8")) if index else {}
    except(OSError,ValueError):old={}
    here=[x[:-5] for x in (os.listdir(d) if os.path.isdir(d) else []) if x.endswith(".path")];new={x:old[x] if x in old else open(d+x+".path",encoding="utf8").read().strip() for x in here}
    if index and new!=old:t=index+f".{os.getpid()}";json.dump(new,open(t,"w",encoding="utf8"),ensure_ascii=False);os.replace(t,index)
    return new
def remembered(out,mine,listed,how="by its last list, the Mac is silent",home=S+"own-texts-secured/"):
    """🕯️ What is known of Macs that are no longer asked, such as g1-m05 (Windows, silent since 31 December 2026, 194 paths of its own secured): its last list of unsent files and the texts secured from it. For those paths only it still stops a landing (coordinating session, 1 January 2027, 19:46)."""
    own=[]
    for m in out:
        d=home+"g1-"+m+"/";kept={}
        for x,p in names_kept(d,INDEX+m+".json" if home==S+"own-texts-secured/" else None).items():kept.setdefault(p,set()).add(x)
        for p in mine:
            for s in sorted({r["sha256"] for r in listed.get(p,[]) if r["machine"]=="g1-"+m}|kept.get(p,set())):
                if s not in mine[p]:own.append((m,p,s,how))
    return own
def verdict(ask,new,own,why,gap):
    """🚦️ 3: an own text without a yes; 5: a file nobody answered for, whatever reason the stage gives; 0 only when every row is there."""
    return 3 if ask or new or own and not why else 5 if gap else 0
def main(s):
    SILENT_=SILENT;began=time.time()
    d=json.load(open(S+s+"/stage.json",encoding="utf8"));paths=sorted(set(d["bases"])|set(d.get("deletes") or []));mine={p:{x for x in(sha(L+p),sha(S+s+"/tree/"+p)) if x} for p in paths}
    ALL=macs.to_ask(paths);still=[m for m in macs.OFF if m not in ALL];asked=[m for m in ALL if m not in SILENT_];size=lambda p:max([os.path.getsize(q) for q in(L+p,S+s+"/tree/"+p) if os.path.isfile(q)],default=0)
    with cf.ThreadPoolExecutor(len(asked)) as e:fresh=dict(zip(asked,e.map(lambda m:every(m,paths,size,ask),asked)))
    late=unheard(fresh,paths)
    if late:
        print("SECOND QUESTION after 20 s, to these alone:",*["g1-"+m for m in late]);time.sleep(20)
        with cf.ThreadPoolExecutor(len(late)) as e:fresh.update({m:{**(fresh[m] or {}),**r} for m,r in zip(late,e.map(lambda m:every(m,[p for p in paths if p not in (fresh[m] or {})],size,ask),late)) if r is not None})
    for m in sorted(set(ALL)&macs.also()&set(macs.OFF)):
        if fresh.get(m) is None or unheard({m:fresh[m]},paths):print(f"SWITCHED OFF AND SILENT, its own texts as far as the secured copies know them: g1-{m}");ALL=[x for x in ALL if x!=m];fresh.pop(m,None);still.append(m)
    told=time.time()
    fresh.update({m:None for m in ALL if m in SILENT_});asked_={(p,x) for r in fresh.values() if r for p,x in r.items() if x and len(x)==64 and x not in mine.get(p,())};sent=carried({x for _,x in asked_},where=paths_of(asked_))
    try:u=json.load(open(S+"unsent-by-path.json",encoding="utf8"))
    except (OSError,ValueError):u={"paths":{},"copied":{}}
    own,unknown=judge(fresh,mine,sent,u["paths"],u["copied"],time.time());when=lambda v:time.strftime("%d %H:%M",time.localtime(v/1000)) if v else "ever"
    resting_=remembered(still,mine,{},"by its secured copy, its sync is off");quiet=[o for o in remembered([m for m in macs.left_out() if m not in still],mine,u["paths"])]+resting_;known=carried({x for _,_,x,_ in quiet},where=paths_of({(p,x) for _,p,x,_ in quiet})) if quiet else ();own+=[o for o in quiet if o[2] not in known]
    for m,p,x,how in own:print(f"OWN TEXT, NEVER SENT: g1-{m} | {x[:12]} | {how} | {'secured' if secure('g1-'+m,p,x) else 'NOT SECURED'} | {p}")
    gap=unasked(unknown,d.get("ownTextsUnaskedAllowed"))
    for m,p in gap:
        if fresh.get(m) is not None:print(f"NO ANSWER FOR THIS FILE: g1-{m} | {fresh[m].get(p,'left out')} | {p}")
    for m in sorted({m for m,_,_ in unknown}):print(f"NOT KNOWN: g1-{m} | {sum(a==m for a,_,_ in unknown)} of {len(paths)} files | not in the list, whose copy is of {when(u['copied'].get('g1-'+m))}")
    asked=sum(r is not None for r in fresh.values());why=d.get("ownTextsReason")
    print(f"OWN TEXTS: {len(own)} on {len({m for m,*_ in own})} machines, {asked} of {len(ALL)} machines answered, {sum(len(r or ()) for r in fresh.values())} of {len(ALL)*len(paths)} rows, {len(paths)} files | machines {told-began:.0f} s, journals and list {time.time()-told:.0f} s | {time.strftime('%T')}"+(f" | passed: {why}" if why and own else ""))
    print("RESTING, asked only whether their sync is off, own texts from the secured copies:",*["g1-"+m for m in still]) if still else print(macs.said())
    calm,own=resting(own,secure,asleep,stage=s,answered=str(d.get("ownTextsAskedWorkerReadiness") or ""))
    for m,p,x,_ in calm:print(f"OFF, LATER TO BE JOINED: g1-{m} | {x[:12]} | secured, in resting-own-texts.jsonl | {p}")
    R=reader();joined,own,wrong=R.split(own,R.whole(s),secure,careful)
    for w in wrong:print("THE RECORD readAndJoined DOES NOT HOLD:",w)
    for m,p,x,_ in joined:print(f"READ AND JOINED, may be replaced: g1-{m} | {x[:12]} | secured | {p}")
    odd=strangers(own,d)
    for m,p,x in odd:print(f"NOT NAMED, no landing: g1-{m} | {x[:12]} | {p}")
    if odd:print("WHY IT STOPS: this stage names each text it replaces by its sum, and here lies another one: read it, join it, name it anew");return 3
    passed,both,wrong=named_one_by_one(twice_new(own,d["bases"]),d,secure,time.time())
    for w in wrong:print("THE NAMED YES DOES NOT HOLD:",w)
    for m,p,x in passed:print(f"REPLACED BY A NAMED YES: g1-{m} | {x[:12]} | secured | {p} | {d['replacesOwnNewTexts']['whose']}")
    own=[o for o in own if (o[0],o[1],o[2]) not in {tuple(b) for b in passed}]
    for m,p,x in both:print(f"NEW ON BOTH SIDES, no landing: g1-{m} | {x[:12]} | {p}")
    if both:print("WHY IT STOPS: a running Mac has another text where we bring a new file. No reason in the stage opens this, only the coordinating session's yes for each text by its sum (`replacesOwnNewTexts`); otherwise lay it anew without these files (take-what-lies-still.py)");return 3
    ask_=[(m,p) for m,p,*_ in own if careful(p)];yes=d.get("ownTextsAskedWorkerReadiness")
    for m,p in ask_:print(f"ASK worker-readiness FIRST: g1-{m} | {p}"+(f" | answered: {yes}" if yes else ""))
    short=standing(own,time.time()) if own else ["no own text"]
    if own and not short:print("STANDING YES holds: "+", ".join(sorted({"g1-"+m for m,*_ in own}))+" only, secured, sync off, closed for jobs");why=why or "standing yes"
    elif own and not why:print("no standing yes:","; ".join(short[:4]))
    new=unread(own,d.get("ownTextsAllowed"))
    for m,p,x in new:print(f"CHANGED SINCE IT WAS READ, back to change-sets: g1-{m} | {x[:12]} | {p}")
    code=verdict(bool(ask_ and not yes),new,own,why,gap)
    if code==3:print("WHY IT STOPS: an own text that somebody has to read first; then ownTextsReason in the stage says why it may pass")
    return code
def test():
    import tempfile as tf
    with tf.TemporaryDirectory() as h:
        w=lambda n,p:open(h+"/"+n+".path","w",encoding="utf8").write(p+"\n");w("1","a");k=h+"/index";assert names_kept(h+"/",k)=={"1":"a"};w("2","b");assert names_kept(h+"/",k)=={"1":"a","2":"b"}==json.load(open(k));os.remove(h+"/1.path");assert names_kept(h+"/",k)=={"2":"b"} and names_kept(h+"/none/")=={};os.remove(h+"/2.path")
        os.makedirs(h+"/g1-m05");open(h+"/g1-m05/"+"c"*64+".path","w",encoding="utf8").write("p\n");open(h+"/g1-m05/"+"c"*64,"w").write("x");W="by its last list, the Mac is silent"
        assert remembered(["m05","m04"],{"p":{"a"*64},"q":{"b"*64},"z":set()},{"q":[{"machine":"g1-m05","sha256":"d"*64},{"machine":"g1-m05","sha256":"b"*64},{"machine":"g1-m07","sha256":"e"*64}]},home=h+"/")==[("m05","p","c"*64,W),("m05","q","d"*64,W)] and remembered(["m05"],{"p":{"c"*64}},{},home=h+"/")==[] and remembered([],{"p":set()},{},home=h+"/")==[]
    F={"":{"a"},"a":{"b.ts"}};f=lambda m,d:F.get(d);assert gone("m","a/c.ts",f) and not gone("m","a/b.ts",f) and gone("m","a/x/y.ts",f) and not gone("m","a/c.ts",lambda m,d:"") and not gone("m","q/r",lambda m,d:None)
    assert unheard({"a":{"p":1,"q":None},"b":None,"c":{"p":1}},["p","q"])==["b","c"]
    o=lambda m,q:{p:"error refused" for p in q};assert every("m",["a","b"],lambda p:1,o,lambda m,p:p=="a")=={"a":None,"b":"error refused"}
    a,b,c,e=[x*64 for x in "abce"];mine={"p":{a,b},"q":{a}};L1={"p":[{"machine":"g1-m03","sha256":c}]}
    assert judge({"m02":{"p":a,"q":a}},mine,set(),{},{},0)==([],[]),"live's text";assert judge({"m02":{"p":b,"q":None}},mine,set(),{},{},0)==([],[]),"the stage's text, no file"
    assert judge({"m02":{"p":c,"q":a}},mine,{c},{},{},0)==([],[]),"an older text that was sent once";assert judge({"m02":{"p":c,"q":a}},mine,set(),{},{},0)==([("m02","p",c,"asked now")],[]),"own"
    own,no=judge({"m03":None,"m14":None},mine,set(),L1,{"g1-m03":5},0);assert own==[("m03","p",c,"by the list")] and no==[("m03","q",5),("m14","p",None),("m14","q",None)],(own,no)
    own,no=judge({"m02":{"p":"error too large","q":a}},mine,set(),{},{},0);assert not own and no==[("m02","p",None)]
    own,no=judge({"m03":{"q":a}},mine,set(),L1,{"g1-m03":5},0);assert not own and no==[("m03","p",None)],"a row left out is not known, an old list does not speak for a machine that answered"
    assert unasked(no,None)==[("m03","p")] and unasked(no,["g1-m03"])==[] and unasked(no,["g1-m03:p"])==[] and unasked(no,["g1-m02","g1-m03:","g1-m03:x"])==[("m03","p")]
    held={"p":{a},"q":{a}};short={"m02":{"p":a}};own,no=judge(short,held,set(),{},{},0);assert verdict(False,[],own,"a reason",unasked(no,None))==5 and verdict(False,[],own,None,[])==0 and verdict(False,[],[("m02","p",c,"")],None,no)==3,"asked two, answered one: never passes"
    assert pieces(["a","b","c"],lambda p:900_000)==[["a"],["b"],["c"]] and pieces(["a","b"],lambda p:10)==[["a","b"]] and pieces([],len)==[]
    cut=lambda m,q:{p:"x" for p in q[:2]};assert every("m",list("abcde"),lambda p:10,cut)=={p:"x" for p in "abcde"},"left out rows are asked for alone"
    deaf=lambda m,q:{p:"x" for p in q if p!="c"};assert "c" not in every("m",list("abc"),lambda p:10,deaf) and every("m",["a"],lambda p:1,lambda m,q:None) is None
    assert judge({"m03":None},{"p":{c}},set(),L1,{},0)[0]==[],"the list names the stage's own text"
    assert answer('noise {"ok":true,"result":{"rows":[{"path":"p","sha256":"x"},{"path":"q","error":"missing"},{"path":"r","error":"big"}]}} tail')=={"p":"x","q":None,"r":"error big"} and answer("nothing")is None
    assert careful("a/🚦️ready/🟦️.ts") and careful("a/🔁️replica/x/🟦️.ts") and not careful("a/🚦️ready/🩹️degraded/🟦️.ts") and not careful("a/🟦️.ts")
    assert unread([o1:=("m11","p","abc","y")],None)==[] and unread([o1],["ab"])==[] and unread([o1],["ff"])==[("m11","p","abc")]
    with tempfile.TemporaryDirectory() as d:
        for m,off in(("m12",False),("m02",True),("m17",False)):os.makedirs(f"{d}/g1-{m}");json.dump({"sync":off,"wallMs":1e6},open(f"{d}/g1-{m}/attest.json","w"))
        open(d+"/marks","w").write(json.dumps({"rows":[{"origin":"g1-m12","untilMs":3e6},{"origin":"g1-m02","untilMs":3e6}]}));ok=lambda *a:True;go=lambda own,now=1010,keep=ok:standing(own,now,d,d+"/marks",keep);o=lambda m:(m,"p","x","y")
        assert go([o("m12")])==[] and go([o("m17")])==["g1-m17 is not covered"] and go([o("m02")])==["g1-m02 is not covered"] and "does not report" in go([o("m12")],2000)[0] and "not secured" in go([o("m12")],1010,lambda *a:False)[0]
        open(d+"/marks","w").write(json.dumps({"rows":[{"origin":"g1-m12","untilMs":1e6}]}));assert go([o("m12")])==["g1-m12 is not closed for jobs"],"a mark that has run out"
    with tempfile.TemporaryDirectory() as d:
        o=lambda m,p="p",x="s1":(m,p,x,"y");rows=[o("m08"),o("m03"),o("m17"),o("m08","a/🚦️ready/🟦️.ts"),o("m08","q","bad")];says={"m08":True,"m03":False,"m17":None}
        for _ in(1,2):calm,left=resting(rows,lambda m,p,x:x!="bad",says.get,d+"/n","s",5);assert calm==[rows[0]] and left==rows[1:],"only what sleeps, is secured and may be passed"
        c=("m08","a/🚦️ready/🟦️.ts","f"*64,"y");ok=lambda *a:True;assert resting([c],ok,says.get,d+"/c")[0]==[] and resting([c],ok,says.get,d+"/c",answered="worker-readiness: "+"f"*12)[0]==[c] and resting([c],ok,says.get,d+"/c",answered="may pass")[0]==[] and resting([("m03",*c[1:])],ok,says.get,d+"/c",answered="f"*12)[0]==[]
        assert [json.loads(l) for l in open(d+"/n",encoding="utf8")]==[{"machine":"g1-m08","path":"p","sha256":"s1","stage":"s","atMs":5000}],"written down once"
    assert twice_new([("m10","n","x","y"),("m10","c","x","y")],{"n":None,"c":"1"})==[("m10","n","x")] and twice_new([],{"n":None})==[]
    s1,s2="1"*64,"2"*64;b1,b2=("m21","n",s1),("m21","o",s2);row=lambda p,x,**k:{"machine":"g1-m21","path":p,"sha256":x,"told":"g1-server-1",**k};y=lambda rows,**k:{"replacesOwnNewTexts":{"whose":"coordinating session, 10:43","atMs":1_000_000,"reason":"live cannot be built without this one file","texts":rows,**k}};go=lambda both,d,keep=lambda *a:True,now=1100:named_one_by_one(both,d,keep,now)
    assert go([b1],{})==([],[b1],[]) and go([b1,b2],y([row("n",s1)]))==([b1],[b2],[]) and go([("m21","n",s2)],y([row("n",s1)]))==([],[("m21","n",s2)],[]),"only the named sum, and the others stop"
    assert go([("m07","n",s1)],y([row("n",s1)]))[0]==[] and go([b1],y([row("n",s1)]),lambda *a:False)==([],[b1],[]),"another Mac, or not secured"
    for d_ in(y([row("n",s1)],whose="live-is-whole, 10:43"),y([row("n",s1)],atMs=None),y([row("n",s1)],reason="needed"),y([row("n",s1[:12])]),y([row("n",s1,told="")]),y([]),y([row(str(i),s1) for i in range(9)]),{"replacesOwnNewTexts":True}):got=go([b1],d_);assert got[0]==[] and got[1]==[b1] and got[2],d_
    assert go([b1],y([row("n",s1)]),now=1000+7300)[2] and go([b1],y([row("n",s1)]),now=900)[2],"too old, or from the future"
    assert strangers([("m21","n",s1,"")],y([row("n",s1)]))==[] and strangers([("m21","n",s2,""),("m01","n",s1,"")],y([row("n",s1)]))==[("m21","n",s2),("m01","n",s1)] and strangers([("m21","n",s2,"")],{})==[]
    with tempfile.TemporaryDirectory() as d:
        b=b"own words";x=hashlib.sha256(b).hexdigest();TEXTS[x]=base64.b64encode(b).decode();assert secure("m","a/b.ts",x,d+"/") and open(d+"/m/"+x,"rb").read()==b and open(d+f"/m/{x}.path").read()=="a/b.ts\n";TEXTS["0"*64]=TEXTS[x];assert not secure("m","a",  "0"*64,d+"/"),"a wrong sum is not kept";assert not secure("m","a","1"*64,d+"/")
    with tempfile.TemporaryDirectory() as d:
        os.makedirs(d+"/m/segments");open(d+"/m/segments/1.jsonl","w").write('{"sha256":"%s","base":"%s"}\n'%("1"*64,"2"*64));open(d+"/m/segments/._1.jsonl","w").write("3"*64);assert carried({"1"*64,"2"*64,"3"*64,"4"*64},d)=={"1"*64,"2"*64} and carried(set(),d)==set()
        k=d+"/book";j=d+"/m/segments/1.jsonl";assert carried({"1"*64,"5"*64},d,k)=={"1"*64} and carried({"1"*64,"5"*64},d,k)=={"1"*64}
        open(j,"a").write('{"sha256":"%s"}\n'%("5"*64));assert carried({"5"*64,"6"*64},d,k)=={"5"*64};os.makedirs(d+"/n/segments");open(d+"/n/segments/2.jsonl","w").write('{"sha256":"%s"}\n'%("6"*64));assert carried({"6"*64},d,k)=={"6"*64}
        open(j,"w").write('{"sha256":"%s"}\n'%("7"*64));assert carried({"7"*64,"8"*64,"5"*64},d,k)=={"7"*64,"5"*64} and set(json.load(open(k))["no"])=={"8"*64}
        t=d+"/t";os.makedirs(t+"/g1-server/segments");q=t+"/g1-server/segments/1.jsonl";w=lambda p,x:json.dumps({"path":p,"sha256":x*64},ensure_ascii=False)+"\n";open(q,"w",encoding="utf8").write(w("🎫️tickets/texts-of-g1-m05/9.rs.txt","9")+w("🎫️tickets/a.txt","8")+w("a/b.rs","8"));assert carried({"9"*64,"8"*64},t)=={"8"*64};k2=t+"/book";carried({"9"*64},t,k2);open(q,"a",encoding="utf8").write(w("🎫️tickets/c.txt","9"));assert carried({"9"*64},t,k2)==set();open(q,"a",encoding="utf8").write(w("c.rs","9"));assert carried({"9"*64},t,k2)=={"9"*64}
        T1="🎫️tickets/own.md";open(q,"a",encoding="utf8").write(w(T1,"a")+w("🎫️tickets/copy-of/own.md.txt","b"));assert carried({"a"*64,"b"*64,"8"*64},t,k2,paths_of([(T1,"a"*64),(T1,"b"*64),("a/b.rs","8"*64)]))=={"a"*64,"8"*64} and carried({"a"*64},t,k2)==set()
    print("passes")
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["--test"] else main(sys.argv[1]) if len(sys.argv)==2 else __doc__)

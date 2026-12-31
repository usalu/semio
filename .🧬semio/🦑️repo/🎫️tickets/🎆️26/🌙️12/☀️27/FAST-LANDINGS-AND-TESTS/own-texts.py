#!/usr/bin/env python3
"""🧍️ own-texts.py <stage>: before a landing, which receiving machine holds a text of its own of a file the stage changes, adds or deletes. An incoming text takes the place of such a text and sets it aside (162 files on three machines on 31 December). Every receiver is asked afresh (mesh verb `read`, one question at a time per machine). Own is a text that is neither live's nor the stage's and that no journal ever carried. Machines that are not asked or do not answer are judged by the hub's list `unsent-by-path.json`: a hit stops, no hit is NOT KNOWN since the time of the copy, never clean. Exit 0: nobody has one; 3: a machine has one, it is named; 4: a machine is not known. It passes with `"ownTextsReason"` in the stage's stage.json, which is printed; for the readiness program and all below `🔁️replica/` only with `"ownTextsAskedWorkerReadiness"` as well. `"ownTextsAllowed"`, a list of sums, binds the reason to the texts that were read. Each one found now is secured below ~/.local/share/semio/own-texts-secured/<machine>/<sum> with its path beside it; nothing else is changed. With --all also g1-m03 and g1-m14, which are otherwise judged by the list. | --test"""
import base64,concurrent.futures as cf,fcntl,glob,hashlib,json,os,subprocess,sys,tempfile,time
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");STORE="/Users/Shared/semio-store/v1/origins"
ALL="m02 m03 m06 m07 m08 m10 m11 m14 m15 m16 m17 m18 m20 m21 m22".split();SILENT={"m03","m14"};TEXTS={}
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
            TEXTS.update({r["sha256"]:r["base64"] for r in x["rows"] if r.get("base64") and "sha256" in r});return {r["path"]:r["sha256"] if "sha256" in r else None if r.get("error") in("missing","refused") else "error "+str(r.get("error")) for r in x["rows"]}
    return None
def ask(m,paths):
    with open(S+f"mesh-one-{m}.lock","w") as h:
        fcntl.flock(h,fcntl.LOCK_EX)
        try:r=subprocess.run(["repo","fleet","mesh","call","g1-"+m,"read","--input=-","--json","--language=en"],input=json.dumps({"paths":paths},ensure_ascii=False).encode(),capture_output=True,timeout=120,cwd=L)
        except subprocess.TimeoutExpired:return None
    return answer(r.stdout.decode(errors="replace"))
def carried(shas):
    """📜️ Which of these texts a journal carried for any path."""
    if not shas:return set()
    files=[f for f in glob.glob(STORE+"/*/segments/*.jsonl") if "/._" not in f];got=set()
    for i in range(0,len(files),400):
        got|={x for x in subprocess.run(["grep","-ohF",*[a for s in shas for a in("-e",s)],"--",*files[i:i+400]],capture_output=True,text=True,env={**os.environ,"LC_ALL":"C"}).stdout.split("\n") if x}
    return got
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
def careful(p):
    """🛑️ Files where a text of a machine's own is never passed by a general reason: the first decides whether a machine is ready, the others whether a silent one begins to send (worker-readiness, 31 December, 14:47)."""
    q=p.replace("\ufe0f","");return q.endswith("🚦ready/🟦.ts") or "/🔁replica/" in q
def main(s,every=False):
    SILENT_=set() if every else SILENT;began=time.time()
    d=json.load(open(S+s+"/stage.json",encoding="utf8"));paths=sorted(set(d["bases"])|set(d.get("deletes") or []));mine={p:{x for x in(sha(L+p),sha(S+s+"/tree/"+p)) if x} for p in paths}
    asked=[m for m in ALL if m not in SILENT_]
    with cf.ThreadPoolExecutor(len(asked)) as e:fresh=dict(zip(asked,e.map(lambda m:ask(m,paths),asked)))
    told=time.time()
    fresh.update({m:None for m in ALL if m in SILENT_});sent=carried({x for r in fresh.values() if r for p,x in r.items() if x and len(x)==64 and x not in mine.get(p,())})
    try:u=json.load(open(S+"unsent-by-path.json",encoding="utf8"))
    except (OSError,ValueError):u={"paths":{},"copied":{}}
    own,unknown=judge(fresh,mine,sent,u["paths"],u["copied"],time.time());when=lambda v:time.strftime("%d %H:%M",time.localtime(v/1000)) if v else "ever"
    for m,p,x,how in own:print(f"OWN TEXT, NEVER SENT: g1-{m} | {x[:12]} | {how} | {'secured' if secure('g1-'+m,p,x) else 'NOT SECURED'} | {p}")
    for m in sorted({m for m,_,_ in unknown}):print(f"NOT KNOWN: g1-{m} | {sum(a==m for a,_,_ in unknown)} of {len(paths)} files | not in the list, whose copy is of {when(u['copied'].get('g1-'+m))}")
    asked=sum(r is not None for r in fresh.values());why=d.get("ownTextsReason")
    print(f"OWN TEXTS: {len(own)} on {len({m for m,*_ in own})} machines, {asked} of {len(ALL)} machines answered, {len(paths)} files | machines {told-began:.0f} s, journals and list {time.time()-told:.0f} s | {time.strftime('%T')}"+(f" | passed: {why}" if why and(own or unknown) else ""))
    ask_=[(m,p) for m,p,*_ in own if careful(p)];yes=d.get("ownTextsAskedWorkerReadiness")
    for m,p in ask_:print(f"ASK worker-readiness FIRST: g1-{m} | {p}"+(f" | answered: {yes}" if yes else ""))
    short=standing(own,time.time()) if own else ["no own text"]
    if own and not short:print("STANDING YES holds: "+", ".join(sorted({"g1-"+m for m,*_ in own}))+" only, secured, sync off, closed for jobs");why=why or "standing yes"
    elif own and not why:print("no standing yes:","; ".join(short[:4]))
    new=unread(own,d.get("ownTextsAllowed"))
    for m,p,x in new:print(f"CHANGED SINCE IT WAS READ, back to change-sets: g1-{m} | {x[:12]} | {p}")
    return 3 if ask_ and not yes or new else 0 if why else 3 if own else 4 if unknown else 0
def test():
    a,b,c,e=[x*64 for x in "abce"];mine={"p":{a,b},"q":{a}};L1={"p":[{"machine":"g1-m03","sha256":c}]}
    assert judge({"m02":{"p":a,"q":a}},mine,set(),{},{},0)==([],[]),"live's text";assert judge({"m02":{"p":b,"q":None}},mine,set(),{},{},0)==([],[]),"the stage's text, no file"
    assert judge({"m02":{"p":c,"q":a}},mine,{c},{},{},0)==([],[]),"an older text that was sent once";assert judge({"m02":{"p":c,"q":a}},mine,set(),{},{},0)==([("m02","p",c,"asked now")],[]),"own"
    own,no=judge({"m03":None,"m14":None},mine,set(),L1,{"g1-m03":5},0);assert own==[("m03","p",c,"by the list")] and no==[("m03","q",5),("m14","p",None),("m14","q",None)],(own,no)
    own,no=judge({"m02":{"p":"error too large","q":a}},mine,set(),{},{},0);assert not own and no==[("m02","p",None)]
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
        b=b"own words";x=hashlib.sha256(b).hexdigest();TEXTS[x]=base64.b64encode(b).decode();assert secure("m","a/b.ts",x,d+"/") and open(d+"/m/"+x,"rb").read()==b and open(d+f"/m/{x}.path").read()=="a/b.ts\n";TEXTS["0"*64]=TEXTS[x];assert not secure("m","a",  "0"*64,d+"/"),"a wrong sum is not kept";assert not secure("m","a","1"*64,d+"/")
    print("passes")
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["--test"] else main(sys.argv[1],"--all" in sys.argv) if len(sys.argv) in(2,3) else __doc__)

#!/usr/bin/env python3
"""🧍️ own-texts.py <stage>: before a landing, which receiving machine holds a text of its own of a file the stage changes, adds or deletes. An incoming text takes the place of such a text and sets it aside (162 files on three machines on 31 December). Every receiver is asked afresh (mesh verb `read`, one question at a time per machine). Own is a text that is neither live's nor the stage's and that no journal ever carried. Machines that are not asked or do not answer are judged by the hub's list `unsent-by-path.json`: a hit stops, no hit is NOT KNOWN since the time of the copy, never clean. Exit 0: nobody has one; 3: a machine has one, it is named; 4: a machine is not known. It passes with `"ownTextsReason"` in the stage's stage.json, which is printed. Each one found now is secured below ~/.local/share/semio/own-texts-secured/<machine>/<sum> with its path beside it; nothing else is changed. With --all also g1-m03 and g1-m14, which are otherwise judged by the list. | --test"""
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
    return 0 if why else 3 if own else 4 if unknown else 0
def test():
    a,b,c,e=[x*64 for x in "abce"];mine={"p":{a,b},"q":{a}};L1={"p":[{"machine":"g1-m03","sha256":c}]}
    assert judge({"m02":{"p":a,"q":a}},mine,set(),{},{},0)==([],[]),"live's text";assert judge({"m02":{"p":b,"q":None}},mine,set(),{},{},0)==([],[]),"the stage's text, no file"
    assert judge({"m02":{"p":c,"q":a}},mine,{c},{},{},0)==([],[]),"an older text that was sent once";assert judge({"m02":{"p":c,"q":a}},mine,set(),{},{},0)==([("m02","p",c,"asked now")],[]),"own"
    own,no=judge({"m03":None,"m14":None},mine,set(),L1,{"g1-m03":5},0);assert own==[("m03","p",c,"by the list")] and no==[("m03","q",5),("m14","p",None),("m14","q",None)],(own,no)
    own,no=judge({"m02":{"p":"error too large","q":a}},mine,set(),{},{},0);assert not own and no==[("m02","p",None)]
    assert judge({"m03":None},{"p":{c}},set(),L1,{},0)[0]==[],"the list names the stage's own text"
    assert answer('noise {"ok":true,"result":{"rows":[{"path":"p","sha256":"x"},{"path":"q","error":"missing"},{"path":"r","error":"big"}]}} tail')=={"p":"x","q":None,"r":"error big"} and answer("nothing")is None
    with tempfile.TemporaryDirectory() as d:
        b=b"own words";x=hashlib.sha256(b).hexdigest();TEXTS[x]=base64.b64encode(b).decode();assert secure("m","a/b.ts",x,d+"/") and open(d+"/m/"+x,"rb").read()==b and open(d+f"/m/{x}.path").read()=="a/b.ts\n";TEXTS["0"*64]=TEXTS[x];assert not secure("m","a",  "0"*64,d+"/"),"a wrong sum is not kept";assert not secure("m","a","1"*64,d+"/")
    print("passes")
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["--test"] else main(sys.argv[1],"--all" in sys.argv) if len(sys.argv) in(2,3) else __doc__)

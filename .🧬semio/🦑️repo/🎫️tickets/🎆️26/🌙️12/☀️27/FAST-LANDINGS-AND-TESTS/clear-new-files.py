#!/usr/bin/env python3
"""⚡️ clear-new-files.py <stage>=<full sum>… | test: the last look for stages of nothing but NEW files, several at once and side by side, for the minutes in which something is shut for everybody. The same questions as clear-for-landing.sh, asked once for all stages together: sums; every file new, none on live, none deleted, none in two of the stages; own texts on any Mac (only on those that are off, secured); nobody exposed; the nine still off; locks a manifest needs; the landing hold; the landing tool's own dry run. What falls away, and why: over whose text (there is none), receivers and the packed commands (no changed file asks for anything), would-promote (nothing new is loaded before a text names it). One stop holds them all. Lifts the holds as the last step.
@see clear-for-landing.sh"""
import concurrent.futures as cf,hashlib,json,os,re,shutil,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");J="new-files-joint-CHECK-ONLY-stage";sys.path.insert(0,T);import macs;RUNNING=tuple(sorted(m[1:] for m in macs.must()-set(macs.OFF)))
GONE=os.path.dirname(os.path.dirname(T))+"/☀️31/LIVE-IS-WHOLE/deleted-on-30-december.txt"
plain=lambda p:p.strip().replace("\ufe0f","")
gone=lambda f=GONE:{plain(l) for l in open(f,encoding="utf8") if l.strip()}
def problems(stages,exists,deleted=frozenset()):
    """⚖️ stages: name to (bases, deletes). What speaks against the quick look."""
    bad=[];seen={}
    for n,(b,d) in stages.items():
        bad+=[f"{n}: deletes something"] if d else [];bad+=[f"{n}: changes {p[-70:]}" for p,h in b.items() if h is not None];bad+=[f"{n}: already on live {p[-70:]}" for p in b if exists(p)];bad+=[f"{n}: deleted on purpose on 30 December {p[-70:]}" for p in b if plain(p) in deleted];bad+=[f"{n} and {seen[p]}: both bring {p[-70:]}" for p in b if p in seen];seen.update({p:n for p in b})
    return bad
def run(name,*words,stdin=None):
    r=subprocess.run([sys.executable,"-I",name if "/" in name else T+"/"+name,*words],capture_output=True,text=True,cwd=L,input=stdin);return r.returncode,r.stdout+r.stderr
def main(words):
    want=dict(w.split("=",1) for w in words);stages={}
    for n,s in want.items():
        d=json.load(open(S+n+"/stage.json",encoding="utf8"));stages[n]=(d["bases"],d.get("deletes") or [])
        got=run("stage-sum.py",n)[1].split(" ")[0]
        if got!=s:print("STILL HELD: another sum",n,got[:16]);return 1
        c=run("packages-rest.py",n)
        if c[0]:print("STILL HELD:",c[1].strip().split("\n")[-1][:400]);return 1
        c=run("place-open.py",n)
        if c[0]:print("STILL HELD: people are at the same files there and are agreeing who goes on |",c[1].strip().split("\n")[0][:240]);return 1
    try:bad=problems(stages,lambda p:os.path.lexists(L+p),gone())
    except OSError:print("STILL HELD: the list of the files deleted on 30 December cannot be read",GONE[-60:]);return 1
    if bad:print(*["STILL HELD: "+b for b in bad[:12]],sep="\n");return 1
    shutil.rmtree(S+J,ignore_errors=True)
    for n,(b,_) in stages.items():
        for p in b:os.makedirs(os.path.dirname(S+J+"/tree/"+p),exist_ok=True);shutil.copyfile(S+n+"/tree/"+p,S+J+"/tree/"+p)
    json.dump({"version":1,"id":J[:-6],"lane":"agent","title":"joint of "+", ".join(want),"after":[],"deletes":[],"bases":{p:None for b,_ in stages.values() for p in b},**({"landingFlags":flags} if (flags:=[f for n in stages for f in json.load(open(S+n+"/stage.json",encoding="utf8")).get("landingFlags",[])]) and len(stages)==1 else {})},open(S+J+"/stage.json","w",encoding="utf8"),ensure_ascii=False)
    expose=os.path.dirname(T)+"/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/exposed-before-a-landing.py"
    os.environ["EXPOSED_ONLY"]=run("macs.py","to-ask",J)[1].strip()
    with cf.ThreadPoolExecutor(5) as e:
        a={k:e.submit(run,*w) for k,w in {"own":("own-texts.py",J),"exposed":(expose,J),"off":("still-off.py",),"locks":("locks-of-a-manifest.py",J),"dry":("land-dry.py",J)}.items()};r={k:v.result() for k,v in a.items()}
    if r["exposed"][0] and not re.search(r"^(?:EXPOSED|NEW FILE BY TWO)",r["exposed"][1],re.M):r["exposed"]=run(expose,J)
    stop=[]
    own=r["own"][1];print("\n".join(l[:190] for l in own.split("\n") if l.startswith(("OFF, LATER","OWN TEXTS"))));stop+=["own texts" ] if r["own"][0] else []
    silent=[m for m in re.findall(r"g1-m\d\d"," ".join(re.findall(r"no answer: (.*?)(?:\||$)",r["exposed"][1],re.M))) if m[4:] in RUNNING];stop+=["running Macs silent: "+" ".join(silent)] if silent else []
    if r["exposed"][0]:
        c,t=run("exposed-but-off.py",S+J+"/stage.json",stdin=r["exposed"][1]);print(t.strip());stop+=["somebody is exposed, or a Mac gave no answer twice: "+r["exposed"][1].strip().split("\n")[-1][:160]] if c else []
    else:print("nobody exposed")
    print(r["off"][1].strip());stop+=["a Mac that was off runs again or is silent"] if r["off"][0] else []
    print(r["locks"][1].strip().split("\n")[-1][:200]);stop+=["a manifest asks for more than its locks hold"] if r["locks"][0] else []
    try:
        rest=json.load(open(os.path.expanduser("~/.local/share/semio/fast-landings/left-behind-now.json"),encoding="utf8"))["files"];brought={p for b,_ in stages.values() for p in b};near=[p for p in rest if p not in brought and not os.path.lexists(L+p) and any(os.path.commonpath([p,q]).count("/")>=min(6,q.count("/")-1) for q in brought)]
        print("named and still absent in the same places after this landing:",len(near),*[p[-90:] for p in near[:5]],sep="\n  " if near else " ")
    except(OSError,ValueError,KeyError):print("what is still absent after this is not known")
    print("dry run of the landing tool:",r["dry"][1].strip().split("\n")[-1][:160]);stop+=["the landing tool would stop: "+" / ".join(l for l in r["dry"][1].split("\n") if l.startswith("STOP"))[:300]] if r["dry"][0] else []
    try:stop+=["landings are held until "+h] if (h:=open(S+"hold-landings-until").read().strip()) and h>time.strftime("%Y-%m-%d %H:%M") else []
    except OSError:pass
    while time.time()<float(os.environ.get("LIFT_NOT_BEFORE") or 0):time.sleep(1)
    if problems(stages,lambda p:os.path.lexists(L+p)) or any(run("stage-sum.py",n)[1].split(" ")[0]!=s for n,s in want.items()):stop.append("something changed meanwhile")
    for n in want:
        c,t=run("approved.py",n);print(t.strip()[:160]);stop+=["the sum of "+n+" is not entered in the coordinating session's approved.txt"] if c else []
    for n in want if not stop else ():
        said=str(json.load(open(S+n+"/stage.json",encoding="utf8")).get("approvedBy") or "");c,t=run("who-stands-for-it.py",n) if said and not said.startswith("standing yes") else run("who-stands-for-it.py","approve",n,"standing yes: new files that live names, unchanged from their author; last look "+time.strftime("%Y-%m-%d %H:%M"));print(t.strip()[:400]);stop+=[n+": it is not said who laid it"] if c else []
    if stop:print(*["STILL HELD: "+s for s in stop],sep="\n");return 1
    f=run("held.py","--where")[1].strip();l=open(f,encoding="utf8").read().split("\n")
    for n in want:
        k=n[:-6]
        if l.count(k)!=1:print("STILL HELD: the list names",k,l.count(k),"times");return 1
        l[l.index(k)]="# "+k+": cleared "+time.strftime("%d %b, %H:%M:%S")+" by clear-new-files.py."
    open(f+".n","w",encoding="utf8").write("\n".join(l));os.replace(f+".n",f)
    for n,s in want.items():print(time.strftime("%T"),"HOLD LIFTED:",n[:-6],s)
    return 0
def test():
    no=lambda p:False;assert len(gone())>=238 and "on purpose" in problems({"a-stage":({"✏️s/x":None},[])},no,{plain("✏️s/x")})[0] and "on purpose" in problems({"a-stage":({"✏s/x":None},[])},no,{plain("✏️s/x")})[0];assert problems({"a-stage":({"x":None},[])},no)==[] and "changes" in problems({"a-stage":({"x":"1"},[])},no)[0] and "already on live" in problems({"a-stage":({"x":None},[])},lambda p:True)[0] and "both bring" in problems({"a-stage":({"x":None},[]),"b-stage":({"x":None},[])},no)[0] and "deletes" in problems({"a-stage":({},["y"])},no)[0];print("all good")
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["test"] else main(sys.argv[1:]) if sys.argv[1:] else __doc__)

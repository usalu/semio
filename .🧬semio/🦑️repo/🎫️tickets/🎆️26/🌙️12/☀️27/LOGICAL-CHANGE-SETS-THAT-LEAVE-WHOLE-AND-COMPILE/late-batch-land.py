"""🧺️ Brings many new files of one machine to live as ONE stage, to take them out of the set its sync copies again in every round. NEEDS THE WORD OF THE COORDINATING SESSION (given for ticket files 31 December 2026, 19:24: one stage of at most 50 from g1-m18 as a trial, then at most 100 a stage for g1-m18 and g1-m21 if the rounds get shorter); without `--word=<text of the yes>` it only looks. Every file must be: new on live and in no journal; quiet for 30 minutes; at most 1 MB; no key or sign-in data in its content; copied into the store again within 20 minutes, so its sync would send it by itself; never known to git, so no remnant and no deletion; no generated file or log, nothing of the repo program; below 🎫️tickets, or, with --code, whole (each #[path], include, relative import and mod names a file of the stage or of live). A file that fails is left out and named, the rest goes; right before the landing all are read again and any change stops the whole stage. Afterwards the machine is asked once whether it keeps its texts. Usage: python3 -I late-batch-land.py <machine> <list.json: paths, or rows with path> [--max=50] [--code] [--word=<yes>] [--gate-minute=<who gave the minute between two steps of the gate, and when>] [--whole: all or none] [--forgotten: with --named, by the word of 31 December 2026: a copy in the store with exactly the present bytes counts however old it is, unless a published list of the machine names the file] [--named: code files that live's code names, 15 quiet minutes, by the word of 20:26] [--base-crate=<file on live that names them all>: standing word of the coordinating session, 31 December 2026, 20:19: where a base crate that others build on does not compile, five quiet minutes, read twice a minute apart, also during a quiet]"""
import base64,glob,hashlib,json,os,posixpath,re,subprocess,sys,time
import os as _o,subprocess as _s,sys as _y;_s.run([_y.executable,"-I",_o.path.join(_o.path.dirname(_o.path.abspath(__file__)),"../FAST-LANDINGS-AND-TESTS/hub-calm.py"),"wait"],check=True)
import importlib.util as u
T=os.path.dirname(os.path.abspath(__file__))+"/";L=T.split(".🧬semio/")[0];H=os.path.expanduser("~/.local/share/semio/");O="/Users/Shared/semio-store/v1/origins/";STOP=T+"🗑️generated/late-new-STOP"
s=u.spec_from_file_location("m",T+"mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M)
A=L+".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py";CLOSED={"g1-m02","g1-m03","g1-m06","g1-m08","g1-m11","g1-m12","g1-m17","g1-m19","g1-m20","g1-m22"}
m,src=sys.argv[1:3];opt={a.split("=")[0]:a.partition("=")[2] for a in sys.argv[3:]};most=int(opt.get("--max") or 50);code="--code" in opt;word=opt.get("--word");now=lambda:time.strftime("%T");QUIET=1800
def no(*w):print(now(),"NOTHING LANDED:",*w,flush=True);sys.exit(1)
base=opt.get("--base-crate")
if base is not None:
    QUIET=300
    if not word:no("--base-crate needs --word")
named="--named" in opt
if named:
    QUIET=900
    if not word:no("--named needs --word")
GATE=os.path.join(os.path.dirname(STOP),"gate-is-landing-STOP")
if os.path.exists(GATE) and not opt.get("--gate-minute"):no("the gate is landing, nothing goes between its steps:",open(GATE,encoding="utf8").read())
if os.path.exists(STOP) and not ((base is not None or named) and "stopped on purpose by change-sets" in open(STOP,encoding="utf8").read()):no("stopped earlier",open(STOP,encoding="utf8").read())
if m in CLOSED:no(m,"is on the closed list")
rows=json.load(open(src,encoding="utf8"));paths=[r if isinstance(r,str) else r["path"] for r in rows];left={}
SECRET=re.compile(rb"""(?i)(?:pass(?:word|wd|phrase)|secret|api[_-]?key|access[_-]?key|auth[_-]?token|bearer|client[_-]?secret|session[_-]?(?:id|cookie)|private[_-]?key)["'`]?\s*(?:[:=]|\bis\b)\s*["'`]?[^\s"'`<>{}()$,;]{8,}|authorization:\s*\w+\s+\S{12,}|https?://[^/\s:@]+:[^/\s:@]+@|\beyJ[A-Za-z0-9_-]{15,}\.[A-Za-z0-9_-]{10,}""")
def copied(h):
    """🔁️ Seconds since the store last got this content, None when it has none: a file its sync tries to send is copied again in every round."""
    for q in ("/Users/Shared/semio-store/v1/blobs/"+h[:2]+"/"+h,"/Users/Shared/semio-store/v1/blobs/"+h[:2]+"/"+h[2:]):
        try:return time.time()-os.stat(q).st_mtime
        except OSError:pass
KEY=re.compile(rb"-----BEGIN [A-Z ]*PRIVATE KEY-----|\b(?:sk-[A-Za-z0-9_-]{20,}|gh[pousr]_[A-Za-z0-9]{30,}|AKIA[0-9A-Z]{16})")
def why(p):
    if os.path.lexists(L+p):return "on live"
    if len((L+p))>256:return "path too long"
    if p.startswith((".git/",".cache/")) or "🗑️generated" in p or p.endswith((".log",".out",".tmp",".lock",".pyc")) or any(x in p.split("/") for x in("target","node_modules","__pycache__")):return "generated"
    if p.startswith("🧰️framework/🛍️products/🦑️repo/"):return "repo program"
    if "🎫️tickets/" not in p and not code:return "not below tickets"
todo=[]
for p in dict.fromkeys(paths):
    w=why(p)
    if w:left[p]=w
    else:todo.append(p)
want={p.encode() for p in todo}
for g in glob.glob(O+"g1-*/segments/*.jsonl"):
    for l in open(g,"rb"):
        i=l.find(b'"path":"')
        if i>=0:
            q=l[i+8:l.find(b'"',i+8)]
            if q in want:left[q.decode()]="a journal knows it"
todo=[p for p in todo if p not in left][:most*2]
def read(ps):
    r=M.read(m,ps,90,25)
    if r is None:no(m,"did not answer for every file")
    return r
X={}
if todo:
    r=read(todo)
    for p in todo:
        x=r[p]
        if not x.get("base64"):left[p]=str(x.get("error") or "not readable");continue
        b=base64.b64decode(x["base64"])
        if time.time()-x["mtimeMs"]/1000<QUIET:left[p]="quiet for only %d min"%((time.time()-x["mtimeMs"]/1000)/60)
        elif len(b)>1_000_000:left[p]="over 1 MB"
        elif KEY.search(b) or SECRET.search(b):left[p]="looks like a key or sign-in data"
        elif copied(x["sha256"]) is None:left[p]="its sync never tried to send it: no copy in the store"
        elif copied(x["sha256"])>1200 and "--forgotten" not in opt:left[p]="its sync does not try to send it"
        elif copied(x["sha256"])>1200 and any(p in open(q,encoding="utf8",errors="replace").read() for q in glob.glob(O+m+"/*.json") if not os.path.basename(q).startswith(("collect","._"))):left[p]="on a list of its machine: conflict, refusal or hold"
        elif len(X)<most:X[p]=(b,x["sha256"],x["mtimeMs"])
if X:
    g=subprocess.run(["nice","-n","19","git","-c","core.fsmonitor=false","-c","core.quotepath=off","log","--format=","--name-only","HEAD","--",*X],cwd=L,capture_output=True,text=True,timeout=600)
    if g.returncode:no("git's history could not be asked",g.stderr[-200:])
    for p in set(g.stdout.split("\n"))&set(X):left[p]="git had it once: a remnant or a deletion";del X[p]
def names(p):
    t=X[p][0].decode("utf8","replace");d=posixpath.dirname(p);N=[]
    if p.endswith(".rs"):N=re.findall(r'#\[path\s*=\s*"([^"]+)"\]',t)+re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"',t)
    if p.endswith((".ts",".tsx",".mjs",".mts")):N=re.findall(r'''(?:from|import)\s*\(?\s*["'](\.[^"']+)["']''',t)
    return [posixpath.normpath(d+"/"+q) for q in N]
if code:
    while True:
        bad={p:q for p in X if "🎫️tickets/" not in p for q in names(p) if q not in X and not os.path.exists(L+q)}
        if not bad:break
        for p,q in bad.items():left[p]="names "+q[-60:];del X[p]
if base is not None or "--whole" in opt:
    late={p:w for p,w in left.items() if w!="on live"}
    if late:no("a set goes together or not at all, not ready:",{p[-40:]:w for p,w in late.items()})
c={}
for w in left.values():k=re.sub(r"\d+ min","n min",w if not w.startswith("names") else "names a missing file");c[k]=c.get(k,0)+1
for p,w in left.items():
    if "key" in w:print("   STAYS, named without content:",p[-150:],flush=True)
print(now(),m,"could go:",len(X),"of",len(paths),"| left out:",c,flush=True)
if not X:sys.exit(0)
key=hashlib.sha256("".join(v[1] for v in X.values()).encode()).hexdigest()[:8];n="late-batch-"+m[3:]+"-"+key+"-stage";S=H+n+"/"
for p,v in X.items():os.makedirs(os.path.dirname(S+"tree/"+p),exist_ok=True);open(S+"tree/"+p,"wb").write(v[0])
json.dump({"version":1,"id":n[:-6],"lane":"agent","title":f"{len(X)} new files of {m} that its sync copies again in every round and does not send","after":[],"bases":{p:None for p in X},"deletes":[]},open(S+"stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
r=subprocess.run([sys.executable,"-I",A,n],cwd=L,capture_output=True,text=True);print(n,(r.stdout+r.stderr)[-900:],flush=True)
if r.returncode:no("the landing checks refuse it",r.returncode)
if not word:print("looked only: no --word");sys.exit(0)
if base is not None:
    t=open(L+base,encoding="utf8").read();d=posixpath.dirname(base)
    for p in X:
        if '"'+posixpath.relpath(p,d)+'"' not in t:no("the file on live does not name",p)
    time.sleep(60)
Y=read(list(X))
if any(Y[p].get("sha256")!=X[p][1] for p in X) or any(os.path.lexists(L+p) for p in X):no("something changed meanwhile")
r=subprocess.run([sys.executable,"-I",A,n,"--write"],cwd=L,capture_output=True,text=True);ok=sum(os.path.isfile(L+p) and hashlib.sha256(open(L+p,"rb").read()).hexdigest()==X[p][1] for p in X)
print(now(),"LANDED" if ok==len(X) else "NOT WHOLE",ok,"of",len(X),(r.stdout+r.stderr)[-600:] if ok<len(X) else "","| word:",word,flush=True)
if 0<ok<len(X):open(STOP,"w",encoding="utf8").write(f"{now()} {n}: landed only in part");sys.exit(3)
if not ok:sys.exit(1)
time.sleep(40);Z=M.read(m,list(X),90,25) or {};k=sum((Z.get(p) or {}).get("sha256")==X[p][1] for p in X);new=sum((Z.get(p) or {}).get("sha256")!=X[p][1] and ((Z.get(p) or {}).get("mtimeMs") or 0)>X[p][2] for p in X)
print(now(),m,"keeps",k,"| newer own text",new,"| unclear",len(X)-k-new,flush=True)

#!/usr/bin/env python3
"""🔎️ names-on-a-mac.py <machine> <stage>[,<stage>...]: would the promoted tool still find every name on a machine that holds texts of its own? Reads there every file the promoted programs read, lays the machine's texts over live, and looks at each changed file of the stages in the three things its sync can do: it KEEPS the own text, it JOINS both (diff3 over live's base; a conflict is said), it LAYS the new one over. Every combination is checked: each name a file imports from another file must be exported there. Names a combination misses and the machine misses today already are told apart. LIMIT: it follows the files the HUB'S promoted programs read and what these import; a module that only this machine has, or that no promoted program loads, is not looked at (31 December, 23:07: `📤️publication/🟦️.ts` of g1-m02 broke in a trial by loading, and this program had called the case safe). For the whole machine load its modules in a closed copy. Reads only, starts nothing on the machine; what a program does at run time it cannot say."""
import base64,importlib.util,itertools,json,os,re,subprocess,sys,tempfile
T=os.path.dirname(os.path.abspath(__file__));s=importlib.util.spec_from_file_location("r",T+"/receivers-have.py");rh=importlib.util.module_from_spec(s);s.loader.exec_module(rh)
S=os.path.expanduser("~/.local/share/semio/");R=os.path.expanduser("~/Documents/semio/");C=R+".🧬semio/🦑️repo/⚡️cache/implementation"
def promoted():
    P=set()
    for x in os.listdir(C):
        c=os.path.join(C,x,"current.json")
        if os.path.isfile(c):P|={r["path"] for r in json.load(open(os.path.join(C,x,json.load(open(c))["digest"]+".json"),encoding="utf8"))["files"]}
    return P
BIG="/* 🐘️ there, but above the size the mesh reads (1 MB): neither missing nor compared */"
def there(m,paths):
    got={};paths=sorted(paths)
    for i in range(0,len(paths),200):
        r=subprocess.run(["repo","fleet","mesh","call",m,"read","--input=-","--json","--language=en"],input=json.dumps({"paths":paths[i:i+200]},ensure_ascii=False).encode(),capture_output=True,timeout=120,cwd=R).stdout.decode();rows=json.JSONDecoder().raw_decode(r[r.find("{"):])[0]["result"]["rows"]
        if {x["path"] for x in rows}!=set(paths[i:i+200]):raise RuntimeError(f"{m} left out files")
        for x in rows:got[x["path"]]=BIG if x.get("error")=="too-large" else None if x.get("error") or x.get("base64") is None else base64.b64decode(x["base64"]).decode("utf8","replace")
    return got
ASKS={};GIVES={}
def asks(p,t):
    k=(p,hash(t))
    if k not in ASKS:ASKS[k]=rh.asks(p,t)
    return ASKS[k]
def gives(t):
    k=hash(t)
    if k not in GIVES:GIVES[k]=set(rh.gives(t))
    return GIVES[k]
STAR=re.compile(r'^\s*export\s*\*\s*from\s*["\'](\.[^"\']+)["\']',re.M);CODE=re.compile(r"\.[cm]?[jt]sx?$")
def exports(p,text,seen=()):
    t=text(p)
    if t is None:return None
    out=set(gives(t))|({"default"} if re.search(r"^\s*export\s+default\b",t,re.M) else set())
    for m in re.finditer(r"^\s*export\s+(?:const|let|var)\s*\{([^}]*)\}\s*=",t,re.M):out|={n.split(":")[-1].split("=")[0].strip() for n in m[1].split(",")}
    for m in re.finditer(r"^\s*export\s*\*\s*as\s+([\w$]+)",t,re.M):out.add(m[1])
    for q in STAR.findall(t):
        n=os.path.normpath(os.path.join(os.path.dirname(p),q))
        if n not in seen:out|=exports(n,text,(*seen,p)) or set()
    return out
def missing(files,text):
    out=set();memo={}
    for p in files:
        t=text(p) if CODE.search(p) else None
        if t is None:continue
        for to,names in asks(p,t).items():
            if to not in memo:memo[to]=exports(to,text) if CODE.search(to) else (set() if text(to) is not None else None)
            if memo[to] is None:out.add((p,to,"the file"))
            elif CODE.search(to):out|={(p,to,n) for n in names-memo[to] if re.match(r"^[\w$]+$",n)}
    return out
def join(own,base,new):
    with tempfile.TemporaryDirectory() as d:
        for n,t in(("a",own),("b",base),("c",new)):open(d+"/"+n,"w",encoding="utf8").write(t)
        r=subprocess.run(["diff3","-m",d+"/a",d+"/b",d+"/c"],capture_output=True,text=True);return r.stdout if r.returncode==0 else None
def main(m,stages):
    P=promoted();live=lambda p:open(R+p,encoding="utf8",errors="replace").read() if os.path.isfile(R+p) else None;new={}
    for n in stages.split(","):
        n=n[:-6] if n.endswith("-stage") else n
        for p in json.load(open(S+n+"-stage/stage.json",encoding="utf8"))["bases"]:new[p]=open(S+n+"-stage/tree/"+p,encoding="utf8").read()
    got=there(m,P|set(new));extra=set()
    while True:
        want={to for p,t in got.items() if t and CODE.search(p) for to in asks(p,t)}|{os.path.normpath(os.path.join(os.path.dirname(p),q)) for p,t in got.items() if t for q in STAR.findall(t)}
        want|={to for p,t in new.items() for to in asks(p,t)};want={w for w in want if w not in got and not w.startswith("..") and "node_modules" not in w}
        if not want:break
        got.update(there(m,want))
    big=[p for p in got if got[p]==BIG];own=[p for p in got if got[p]!=live(p) and p not in big];print(f"{m}: {len(got)} files read, {len(own)} differ from live, {sum(got[p] is None for p in own)} of these are missing there; there but too large to compare: "+(", ".join(p[-50:] for p in big) or "none"),flush=True)
    files=list(got);today=missing(files,got.get);noise=missing(files,live);real=today-noise;print("names the machine misses today and live does not:",len(real),f"({len(today&noise)} more stand on live in the same way, so the reader cannot follow them)");[print("   ",p[-60:],"<-",n,"from",to[-60:]) for p,to,n in sorted(real)[:8]]
    ways={}
    for p,t in new.items():
        w={"KEEPS":got.get(p),"LAYS OVER":t}
        if got.get(p) not in(None,live(p)) and live(p) is not None:w["JOINS"]=join(got[p],live(p),t)
        ways[p]=w;print(p[-70:],{k:("conflict, so it keeps or asks" if v is None else "same as own" if v==got.get(p) and k!="KEEPS" else len(v)) for k,v in w.items()})
    bad=0
    for c in itertools.product(*[[(p,k,v) for k,v in w.items() if v is not None] for p,w in ways.items()]):
        over={p:v for p,_,v in c};x=missing([*files,*[p for p in over if p not in got]],lambda p:over[p] if p in over else got.get(p));cured=len(real-x);x-=today;bad+=bool(x);print("  "," + ".join(f"{p.split('/')[-2]} {k}" for p,k,_ in c),"->",f"no new gap, {cured} of today's {len(real)} closed" if not x else f"MISSES {len(x)}: "+"; ".join(f"{n} ({to[-46:]}) in {p[-46:]}" for p,to,n in sorted(x)[:4]))
    print("RESULT, only for the files the promoted tool reads:","no combination misses a name" if not bad else f"{bad} combinations miss a name");return 1 if bad else 0
if __name__=="__main__":sys.exit(main(*sys.argv[1:3]) if len(sys.argv)==3 else __doc__)

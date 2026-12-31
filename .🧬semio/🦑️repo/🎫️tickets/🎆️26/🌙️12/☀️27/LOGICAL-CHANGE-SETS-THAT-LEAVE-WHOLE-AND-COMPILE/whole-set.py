"""🧲️ Collects ONE whole change set from the machine that writes it: starts at the given files, follows the relative imports of the owner's own texts, and takes every file whose text there differs from live and that no journal of the last three days carries. Stops with a reason, and builds nothing, when live got a version of a taken file after the owner wrote its own (two authors; a landing of the hub from the owner's own stage is the owner's), when the owner wrote a taken file in the last ten minutes, or when a name some taken file imports is not exported by the tree as it would be. `--with <path>=<file>` lays a prepared text (a join) over the owner's. Without problems: a stage. Lands nothing.
Usage: python3 -I whole-set.py <m21> <stage name> <title> <path>… [--with <path>=<file>]…"""
import base64,glob,hashlib,json,os,re,subprocess,sys,time
C=os.path.dirname(os.path.abspath(__file__));R="/Users/ueli/Documents/semio/";W=os.path.expanduser("~/.local/share/semio/names-found/");os.makedirs(W,exist_ok=True)
a=sys.argv[1:];given={}
while "--with" in a:i=a.index("--with");p,f=a[i+1].split("=",1);given[p]=open(f,"rb").read();del a[i:i+2]
owner,name,title,seeds="g1-"+a[0],a[1],a[2],a[3:]
s=open(C+"/missing-now.py",encoding="utf8").read().rsplit("\nmain()",1)[0];b={"__name__":"m","__file__":C+"/missing-now.py"};exec(compile(s,"m","exec"),b)
s=open(C+"/half-names.py",encoding="utf8").read();s=s[:s.index("puts=[(")].replace("for f in glob.glob(S+\"origins/*/segments/*.jsonl\"):","for f in ():");n={"__name__":"n"};old,sys.argv=sys.argv,["x","2000-01-01 00:00","2000-01-01 00:01"];exec(compile(s,"n","exec"),n);sys.argv=old
sha=lambda x:hashlib.sha256(x).hexdigest();live=lambda p:open(R+p,"rb").read() if os.path.isfile(R+p) else None
def journal(paths):
    keys=b"\n".join(json.dumps(p,ensure_ascii=False).encode() for p in paths);out=subprocess.run(["grep","-hFf","/dev/stdin",*(f for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl") if "/._" not in f and time.time()-os.path.getmtime(f)<259200)],input=keys,capture_output=True,env={**os.environ,"LC_ALL":"C"}).stdout;rows={}
    for l in out.splitlines():
        try:r=json.loads(l)
        except ValueError:continue
        if r.get("path") in paths:rows.setdefault(r["path"],[]).append((int(r["hlc"][:13]),r["hlc"].split("-",2)[2],r.get("sha256")))
    return {p:sorted(v) for p,v in rows.items()}
def own(p,last):return last[1]==owner or last[1]=="g1-server" and any(sha(open(f,"rb").read())==last[2] for f in glob.glob(os.path.expanduser("~/.local/share/semio/")+owner[3:]+"-*-stage/tree/"+glob.escape(p)))
taken={};notes=[];stop=[];asked=set();todo=[os.path.normpath(p) for p in seeds]+list(given)
while todo:
    todo=[p for p in dict.fromkeys(todo) if p not in asked and not re.search(r"(^|/)(\.|node_modules)",p)];asked|=set(todo)
    if not todo:break
    _,rows,error=b["ask"](owner,todo)
    if error:stop.append(f"no full answer of {owner}: {error[:90]}");break
    differ=[p for p in todo if rows.get(p,{}).get("base64") and rows[p]["sha256"]!=sha(live(p) or b"\0") or p in given];J=journal(differ) if differ else {};todo=[]
    for p in differ:
        r=rows.get(p) or {};text=given.get(p) or base64.b64decode(r["base64"]);h=J.get(p,[])
        if p not in given:
            if any(x[2]==r["sha256"] for x in h):notes.append(f"{owner} is behind on {p[-70:]}: live stays");continue
            if h and h[-1][0]>r["mtimeMs"] and not own(p,h[-1]):stop.append(f"two authors: {p[-90:]}, live by {h[-1][1]} {time.strftime('%d %H:%M',time.localtime(h[-1][0]/1000))}, {owner} wrote {time.strftime('%d %H:%M',time.localtime(r['mtimeMs']/1000))}")
            if time.time()-r["mtimeMs"]/1000<600:stop.append(f"still being written: {p[-80:]}, {int(time.time()-r['mtimeMs']/1000)} s ago")
            assert sha(text)==r["sha256"]
        taken[p]=text;open(W+sha(text),"wb").write(text);print("take","join" if p in given else "new " if live(p) is None else "edit",sha(text)[:8],p[-80:])
        if re.search(r"\.(ts|tsx|mts)$",p):todo+=sorted(b["half"]["names"](p,text.decode()))
missing=[p for p in seeds if p not in taken and live(p) is None];stop+=[f"{owner} does not have {p[-90:]}" for p in missing]
n["at"]=lambda p,t:taken[p].decode() if p in taken else n["live"](p)
for p,x in taken.items():
    if not re.search(r"\.(ts|tsx|mts)$",p):continue
    for q in b["half"]["names"](p,x.decode()):
        if q not in taken and not os.path.exists(R+q):stop.append(f"no file {q[-80:]} for {p[-60:]}")
    stop+=[f"{k[1]} not exported by {k[2][-70:]} (asked by {p[-60:]})" for k in n["lacks"](p,0)]
dirs={os.path.dirname(p) for p in taken};near={q for d in dirs for q in glob.glob(R+glob.escape(d)+"/**/*.ts*",recursive=True)}|{q for d in dirs for q in glob.glob(R+glob.escape(os.path.dirname(d))+"/**/*.ts*",recursive=True)}
for q in sorted(near):
    q=q[len(R):]
    if q not in taken:stop+=[f"{k[1]} would be gone from {k[2][-60:]} for {q[-70:]}" for k in n["lacks"](q,0,set(taken))]
[print("note",x) for x in dict.fromkeys(notes)];[print("STOP",x) for x in dict.fromkeys(stop)]
if stop or not taken:sys.exit(1)
os.execv(sys.executable,[sys.executable,"-I",C+"/stage-of.py",name,title,*(p+"="+W+sha(x) for p,x in taken.items() if x!=live(p))])

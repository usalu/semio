"""📦️ Brings a whole new crate folder to live as ONE stage, by the word of the coordinating session of 31 December 2026 (18:11). Checks, all or nothing: (1) every file below <folder> on <machine> that live lacks, listed anew; none known to a journal; quiet for 15 minutes counted from the last written one; the folder holds no file that differs from an existing one on live; listed and read again right before the landing, and nothing changed or was added; (2) the machine sends by itself (rules of late-new-land.py); (3) complete: every #[path], mod, include and Cargo path names a file of the stage or of live, live's <workspace manifest> lists each crate; no private key, no generated file, nothing over 1 MB; (4) own texts of other machines: apply-stage.py asks all of them and stops; the machines it does not know are asked here path by path; a file the crate names outside its folder, new on live and unsent, joins the stage under the same conditions; (5) Cargo.toml files are written last. Afterwards the machine is asked once whether it keeps its texts. Usage: python3 -I late-crate-land.py <machine> <folder>[+<folder>…: new crates that need each other, one set] <workspace manifest> [--write]"""
import base64,glob,hashlib,json,os,posixpath,re,subprocess,sys,time
import os as _o,subprocess as _s,sys as _y;_s.run([_y.executable,"-I",_o.path.join(_o.path.dirname(_o.path.abspath(__file__)),"../FAST-LANDINGS-AND-TESTS/hub-calm.py"),"wait"],check=True)
import importlib.util as u
T=os.path.dirname(os.path.abspath(__file__))+"/";L=T.split(".🧬semio/")[0];H=os.path.expanduser("~/.local/share/semio/");O="/Users/Shared/semio-store/v1/origins/";STOP=T+"🗑️generated/late-new-STOP"
s=u.spec_from_file_location("m",T+"mesh_read.py");M=u.module_from_spec(s);s.loader.exec_module(M)
A=L+".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py"
CLOSED={"g1-m02","g1-m03","g1-m06","g1-m08","g1-m11","g1-m12","g1-m17","g1-m19","g1-m20","g1-m22"};UNKNOWN=("g1-m03","g1-m14")
m,top,ws=sys.argv[1:4];tops=[x.rstrip("/") for x in top.split("+")];write="--write" in sys.argv;now=lambda:time.strftime("%T")
def no(*w):print(now(),"NOTHING LANDED:",*w,flush=True);sys.exit(1)
if os.path.exists(STOP):no("stopped earlier",open(STOP,encoding="utf8").read())
if m in CLOSED:no(m,"is on the closed list")
if any(x.startswith("🧰️framework/🛍️products/🦑️repo/") for x in tops):no("belongs to the repo program")
def listed():
    todo,rows=list(tops),{}
    while todo:
        part,todo=todo[:40],todo[40:]
        for t in range(4):
            q=subprocess.run([M.REPO,"fleet","mesh","call",m,"listing","--json","--language=en","--input="+json.dumps({"dirs":part},ensure_ascii=False)],capture_output=True,text=True,timeout=180).stdout
            if "{" in q and "result" in q:break
            time.sleep(10)
        else:no("no clean listing from",m)
        R=json.loads(q[q.index("{"):])["result"];todo+=R.get("rest") or []
        for r in R["rows"]:
            for n,k,size,ms in r.get("entries") or []:
                p=r["dir"]+"/"+n
                if "\ufffd" in p:no("damaged name in the listing",p)
                if k=="d":
                    if n in("target","node_modules",".cache","🗑️generated"):no("generated folder",p)
                    todo.append(p)
                elif k=="f":rows[p]=(size,ms)
                else:no("neither file nor folder",p,k)
    return rows
def texts(rows):
    r=M.read(m,sorted(rows),90,8)
    if r is None:no(m,"did not answer for every file")
    out={}
    for p in rows:
        x=r[p]
        if not x.get("base64"):no("not readable",p,x.get("error"))
        b=base64.b64decode(x["base64"])
        if hashlib.sha256(b).hexdigest()!=x["sha256"]:no("sum differs",p)
        out[p]=(b,x["sha256"],x["mtimeMs"])
    return out
rows=listed()
if not rows:no("no file in the folder")
late=max(ms for _,ms in rows.values())/1000
print(now(),len(rows),"files, last written",time.strftime("%T",time.localtime(late)),flush=True)
if time.time()-late<900:no("quiet for only",int((time.time()-late)/60),"min")
X=texts(rows);new=[p for p in X if not os.path.lexists(L+p)]
for p in X:
    if p not in new and hashlib.sha256(open(L+p,"rb").read()).hexdigest()!=X[p][1]:no("an existing file differs from live, not covered",p)
if not new:no("live has all of them")
def names(p):
    t=X[p][0].decode("utf8","replace");d=posixpath.dirname(p)
    return [posixpath.normpath(d+"/"+q) for q in re.findall(r'#\[path\s*=\s*"([^"]+)"\]',t)+re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"',t)] if p.endswith(".rs") else []
extra={}
for _ in range(5):
    lack=sorted({q for p in new for q in names(p) if q not in X and not os.path.lexists(L+q)})
    if not lack:break
    g=texts({q:None for q in lack})
    for q in lack:
        if time.time()-g[q][2]/1000<900:no("a named file outside the folder is quiet for only",int((time.time()-g[q][2]/1000)/60),"min",q)
        if q.startswith("🧰️framework/🛍️products/🦑️repo/"):no("names an unsent file of the repo program",q)
    X.update(g);extra.update({q:None for q in lack});new+=lack
if extra:print(now(),"with",len(extra),"named file(s) outside the folder:",[q[-70:] for q in extra],flush=True)
want={p.encode() for p in new}
for g in glob.glob(O+"g1-*/segments/*.jsonl"):
    b=open(g,"rb").read()
    for p in want:
        if b'"path":"'+p+b'"' in b:no("a journal knows",p.decode())
there=lambda p:posixpath.normpath(p) in new or posixpath.normpath(p)+"/Cargo.toml" in new or os.path.exists(L+posixpath.normpath(p))
manifest=open(L+ws,encoding="utf8").read();wd=posixpath.dirname(ws);member=set(re.findall(r'"([^"]+)"',manifest))
for p in new:
    b=X[p][0];d=posixpath.dirname(p)
    if len(b)>1_000_000:no("over 1 MB",p)
    if re.search(rb"-----BEGIN [A-Z ]*PRIVATE KEY-----",b):no("looks like a private key",p)
    if not p.endswith((".rs",".toml")):continue
    t=b.decode("utf8")
    if p.endswith("Cargo.toml"):
        if "[package]" in t and posixpath.relpath(d,wd) not in member:no("live's workspace does not list",d)
        for q in re.findall(r'path = "([^"]+)"',t)+[posixpath.join(q,"Cargo.toml") for q in re.findall(r'workspace = "([^"]+)"',t)]:
            if not there(posixpath.join(d,q)):no(p[-60:],"names",q)
        have=re.findall(r'^\s*([A-Za-z0-9_-]+)\s*=\s*\{\s*workspace\s*=\s*true',t,re.M)
        for q in have:
            if not re.search(r'^\s*(?:"?'+re.escape(q)+r'"?\s*=|\[workspace\.dependencies\."?'+re.escape(q)+r'"?\])',manifest,re.M):no(p[-60:],"needs",q,"from the workspace, which lacks it")
    else:
        for q in re.findall(r'#\[path\s*=\s*"([^"]+)"\]',t)+re.findall(r'include(?:_str|_bytes)?!\(\s*"([^"]+)"',t):
            if not there(posixpath.join(d,q)):no(p[-60:],"names",q)
        plain=re.sub(r'#\[path\s*=\s*"[^"]+"\]\s*(?:pub(?:\([a-z]+\))?\s+)?mod\s+\w+\s*;',"",t)
        for q in re.findall(r'^\s*(?:pub(?:\([a-z]+\))?\s+)?mod\s+(\w+)\s*;',plain,re.M):
            if not(there(d+"/"+q+".rs") or there(d+"/"+q+"/mod.rs")):no(p[-60:],"mod",q)
for o in UNKNOWN:
    r=M.read(o,new,90,8)
    if r is None:no(o,"gave no clean answer about own texts")
    for p in new:
        if r[p].get("sha256") and r[p]["sha256"]!=X[p][1]:no(o,"holds a text of its own at",p)
new.sort(key=lambda p:(p.endswith("Cargo.toml"),p));key=hashlib.sha256("".join(X[p][1] for p in new).encode()).hexdigest()[:8];n="late-crate-"+m[3:]+"-"+key+"-stage";S=H+n+"/"
for p in new:os.makedirs(os.path.dirname(S+"tree/"+p),exist_ok=True);open(S+"tree/"+p,"wb").write(X[p][0])
json.dump({"version":1,"id":n[:-6],"lane":"agent","title":f"A new crate of {m} that live's workspace already lists, whole, before its machine sends it","after":[],"bases":{p:None for p in new},"deletes":[]},open(S+"stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
print(now(),"complete:",len(new),"files,",n,flush=True);[print("   ",p[-90:],flush=True) for p in new]
r=subprocess.run([sys.executable,"-I",A,n],cwd=L,capture_output=True,text=True);print((r.stdout+r.stderr)[-1500:],flush=True)
own=set(re.findall(r"OWN TEXT, NEVER SENT: (g1-m\d\d)",r.stdout))
if r.returncode and own=={m}:no("a text was changed meanwhile on",m)
if r.returncode:no("the landing checks refuse it",r.returncode)
if not write:sys.exit(0)
again=listed()
if again!=rows:no("the folder changed meanwhile")
if any(os.path.lexists(L+p) for p in new):no("one of them came by itself meanwhile")
Y=texts({**rows,**extra})
if any(Y[p][1]!=X[p][1] for p in X):no("a text changed meanwhile")
r=subprocess.run([sys.executable,"-I",A,n,"--write"],cwd=L,capture_output=True,text=True)
ok=[p for p in new if os.path.isfile(L+p) and hashlib.sha256(open(L+p,"rb").read()).hexdigest()==X[p][1]]
print(now(),"LANDED" if len(ok)==len(new) else "NOT WHOLE",len(ok),"of",len(new),(r.stdout+r.stderr)[-700:] if len(ok)<len(new) else "",flush=True)
if 0<len(ok)<len(new):open(STOP,"w",encoding="utf8").write(f"{now()} {n}: landed only in part");sys.exit(3)
if not ok:sys.exit(1)
time.sleep(40);Z=M.read(m,new,90,8) or {}
for p in new:
    z=Z.get(p) or {}
    print("   ",m,"keeps it" if z.get("sha256")==X[p][1] else "has a newer own text" if (z.get("mtimeMs") or 0)>X[p][2] else "UNCLEAR, look",p[-70:],flush=True)

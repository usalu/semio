"""Saves what the sync set aside on a machine (gate verb `lost`, reading only) and nobody has: contents that are neither a blob of the store, nor live's text, nor in git, nor in the saved copies of the unpublished edits of that machine. Usage: set-aside-save.py <machine> [--list]. Writes to `~/.local/share/semio/<machine>-set-aside-2026-12-28` with `index.json`; goes on where it stopped. Names that look like secrets are left out and named."""
import base64,glob,hashlib,json,os,re,shutil,subprocess,sys,time
M=sys.argv[1];os.chdir("/Users/ueli/Documents/semio");S=os.path.expanduser("~/.local/share/semio/");D=S+M[3:]+"-set-aside-2026-12-28/";os.makedirs(D+"by-sha",exist_ok=True)
def call(q):
    for _ in range(6):
        try:
            o=subprocess.run(["lockf","-k","/private/tmp/claude-501/s/520699792670/scratchpad/mesh.lock","repo","fleet","mesh","call",M,"lost","--json","--language=en","--input=-"],input=json.dumps(q).encode(),capture_output=True,timeout=400,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"}).stdout.decode();return json.JSONDecoder().raw_decode(o[o.index('{"'):])[0]["result"]
        except Exception as e: print(time.strftime("%T"),type(e).__name__,flush=True);time.sleep(15)
L=D+"rounds.json"
if os.path.exists(L): R=json.load(open(L))
else:
    R=[];after=None
    while True:
        r=call({"op":"list","sinceMs":0,"limit":200,**({"after":after} if after else {})})
        if not r: sys.exit("no answer")
        R+=r["rows"];after=r.get("next")
        if not after: break
    json.dump(R,open(L,"w"),ensure_ascii=False)
h=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
C=[b for b in glob.glob(S+"unpublished-edits-*/"+M)+glob.glob(S+"unpublished-edits-*/"+M+"*/tree")+glob.glob(S+M[3:]+"-*/tree")+glob.glob(S+M[3:]+"-*/tree-store-only") if os.path.isdir(b)]
sec=re.compile(r"(^|/)(\.env[^/]*|[^/]*\.(pem|key|p12|sqlite[^/]*)|[^/]*(secret|password|credential)[^/]*)$",re.I)
U={};why={"store":0,"live":0,"copy":0,"secret":0,"known here":0}
for x in R:
    s=x.get("sha256")
    if not s: why["no checksum"]=why.get("no checksum",0)+1;continue
    if s in U: continue
    if os.path.exists(D+"by-sha/"+s): why["known here"]+=1
    elif os.path.exists("/Users/Shared/semio-store/v1/blobs/"+s[:2]+"/"+s): why["store"]+=1
    elif s==h(x["path"]): why["live"]+=1
    elif any(s==h(b+"/"+x["path"]) for b in C): why["copy"]+=1
    elif sec.search(x["path"]): why["secret"]+=1
    else: U[s]=x
P=list(U.values());oids=[]
for i in range(0,len(P),400):
    out=subprocess.run(["git","--no-optional-locks","log","--all","--format=","--raw","--no-abbrev","--no-renames","--"]+[x["path"] for x in P[i:i+400]],capture_output=True,text=True).stdout;oids+=re.findall(r"^:\d+ \d+ [0-9a-f]{40} ([0-9a-f]{40})",out,re.M)
known=set()
if oids:
    import tempfile
    with tempfile.TemporaryFile() as names:
        names.write(("\n".join(sorted(set(oids)-{"0"*40}))+"\n").encode());names.seek(0)
        g=subprocess.Popen(["git","--no-optional-locks","cat-file","--batch"],stdin=names,stdout=subprocess.PIPE,env={**os.environ,"GIT_NO_LAZY_FETCH":"1"})
        for head in g.stdout:
            k=head.split()
            if len(k)<3: continue
            n=int(k[2]);d=hashlib.sha256()
            while n:
                c=g.stdout.read(min(n,1048576))
                if not c: sys.exit("git ended early")
                d.update(c);n-=len(c)
            g.stdout.read(1);known.add(d.hexdigest())
        if g.wait(): sys.exit("git failed")
G=[s for s in U if s in known]
for s in G: del U[s]
print(M,"rounds",len(R),why,"in git",len(G),"UNKNOWN",len(U),"bytes",sum(x["bytes"] for x in U.values()),"too large",sum(x["bytes"]>1048576 for x in U.values()),"copies compared",len(C),flush=True)
json.dump(list(U.values()),open(D+"unknown.json","w"),ensure_ascii=False,indent=1)
if "--list" in sys.argv: sys.exit()
todo=[x for x in U.values() if x["bytes"]<=1048576];by={x["round"]:x for x in todo};Q=list(by);got=0
while Q:
    if shutil.disk_usage(D).free<24*2**30: sys.exit("less than 24 GiB free")
    r=call({"op":"read","rounds":Q[:60]})
    if not r: sys.exit("no answer, start again")
    done=set()
    for x in r["rows"]:
        done.add(x.get("round"))
        if x.get("base64") is None: print("no",x.get("round"),x.get("error"));continue
        b=base64.b64decode(x["base64"]);assert hashlib.sha256(b).hexdigest()==x["sha256"];open(D+"by-sha/"+x["sha256"],"wb").write(b);got+=1
    if not done: Q=Q[1:];continue
    Q=[q for q in Q if q not in done];print(time.strftime("%T"),"saved",got,"left",len(Q),flush=True)
I=[dict(x,file="by-sha/"+x["sha256"]) for x in json.load(open(D+"unknown.json")) if os.path.exists(D+"by-sha/"+x["sha256"])];json.dump(I,open(D+"index.json","w"),ensure_ascii=False,indent=1);print("DONE",M,"saved",got,"index",len(I))

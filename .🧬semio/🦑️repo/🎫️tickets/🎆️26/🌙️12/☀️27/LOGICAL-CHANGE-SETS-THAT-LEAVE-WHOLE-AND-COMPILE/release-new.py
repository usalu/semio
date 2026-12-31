"""🕊️ Stages the new files a machine cannot send by itself (they wait for the question to git's whole history). Takes <m>-quiet.json (still-same.py: there now, byte for byte the saved text, not written for 30 minutes) and lets a file through only when: live lacks the path; no journal ever named it, no delete either; git does not ignore it and it is no key or secret; at most 1 MiB; it parses if it is JSON; every relative import leads to live or into the same stage, with every imported name. Files that import each other stay together. Kinds apart: tickets, tools, code, staffage; at most 100 files a stage, called <m>-free-<kind>-<n>-stage. Lands nothing.
Usage: python3 -I release-new.py <m03>"""
import collections,glob,hashlib,json,os,re,sqlite3,subprocess,sys,time,zlib
C=os.path.dirname(os.path.abspath(__file__));m=sys.argv[1];L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";Q=json.load(open(L+m+"-quiet.json"));assert time.time()-os.path.getmtime(L+m+"-quiet.json")<1500,"the look at the machine is older than 25 minutes"
s=open(C+"/half-names.py",encoding="utf8").read();s=s[:s.index("puts=[(")].replace("for f in glob.glob(S+\"origins/*/segments/*.jsonl\"):","for f in ():");n={"__name__":"n"};old,sys.argv=sys.argv,["x","2000-01-01 00:00","2000-01-01 00:01"];exec(compile(s,"n","exec"),n);sys.argv=old
s=open(C+"/half-sets.py",encoding="utf8").read().rsplit("\nmain()",1)[0];h={"__name__":"h"};exec(compile(s,"h","exec"),h)
d=sqlite3.connect(f"file:{L}{m}-unsent.sqlite?mode=ro",uri=True,timeout=60);cols=[r[1] for r in d.execute("pragma table_info(texts)")];body=next(c for c in cols if c in("zlib","text","content","body","data","z"));X={};no={}
for p,k in Q.items():
    r=d.execute(f"select {body} from texts where sha256=?",(k,)).fetchone();b=r and r[0]
    if b is not None and hashlib.sha256(b).hexdigest()!=k:
        try:b=zlib.decompress(b)
        except zlib.error:b=None
    if b is None or hashlib.sha256(b).hexdigest()!=k:no[p]="no saved text"
    else:X[p]=b
seen=set()
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in X:seen.add(p)
r=subprocess.run(["git","-c","core.fsmonitor=false","check-ignore","--no-index","-z","--stdin"],cwd=R,input="\0".join(X).encode(),capture_output=True,env={**os.environ,"GIT_OPTIONAL_LOCKS":"0"});assert r.returncode in(0,1),"git check-ignore failed: "+r.stderr.decode()[:200]
ig=set(r.stdout.decode().split("\0"));o={};exec(open(L+"once.py",encoding="utf8").read(),o);once=o["once_live"](list(X))
HOLDS=[x for x in open(L+"code-holds.txt",encoding="utf8").read().split("\n") if x];waiting={}
for D in glob.glob(L+m+"-free-*-stage"):
    if not glob.glob(D+"-rollback-*") and os.path.isfile(D+"/stage.json"):
        for p in json.load(open(D+"/stage.json"))["bases"]:waiting[p]=D
def why(p,b):
    if any(p.startswith(x) for x in HOLDS if "🧍️staffage" not in x):return "held folder, for the main session"
    if p in waiting:return "already in "+os.path.basename(waiting[p])+("" if open(waiting[p]+"/tree/"+p,"rb").read()==b else " WITH AN OLDER TEXT: that stage must not land")
    if os.path.lexists(R+p):return "on live"
    if p in seen:return "a journal names it"
    if p in once:return "live once had it: "+str(once[p])
    if p in ig or "/🗑️generated/" in p:return "ignored or generated"
    if re.search(r"(^|/)(\.env|secrets?/)|\.(pem|key|p12|pfx)$",p) or re.search(rb"-----BEGIN [A-Z ]*PRIVATE KEY|sk-ant-|ghp_[A-Za-z0-9]{30}",b):return "secret"
    if len(b)>1<<20:return "over 1 MiB"
    if len(p.encode())>1000 or len(p)>256:return "path too long"
    if p.endswith(".json"):
        try:json.loads(b)
        except ValueError:return "JSON does not parse"
no.update({p:w for p,b in X.items() if (w:=why(p,b))})
X={p:b for p,b in X.items() if p not in no};ticket=lambda p:p.startswith(".🧬semio/");n["at"]=lambda p,t:X[p].decode() if p in X else n["live"](p);src=lambda p:re.search(r"\.(ts|tsx|mts|mjs|js|rs)$|(^|/)Cargo\.toml$",p) and not ticket(p);links={}
while True:
    bad={}
    for p in X:
        if not src(p):continue
        t=X[p].decode("utf8","replace");links[p]=N=h["names"](p,t);miss=[q for q in N if q not in X and not os.path.exists(R+q) and "$" not in q]
        if miss:bad[p]="waits for "+miss[0][-70:]
        elif n["TS"].search(p):
            l=n["lacks"](p,0)
            if l:k=sorted(l)[0];bad[p]=f"name {k[1]} not in {k[2][-60:]}"
    if not bad:break
    no.update(bad);X={p:b for p,b in X.items() if p not in bad}
root={p:p for p in X}
def top(p):
    while root[p]!=p:p=root[p]
    return p
for p in X:
    for q in links.get(p,()):
        if q in X:root[top(q)]=top(p)
kind=lambda p:"tickets" if ticket(p) else "staffage" if p.startswith("🎓️teaching/🏛️architecture/🧍️staffage/") else "tools" if "/🦑️repo/🔨️modules/" in p or "/🏃️process/" in p else "code";G=collections.defaultdict(list)
for p in X:G[top(p)].append(p)
packs=collections.defaultdict(list)
for g in sorted(G.values(),key=lambda g:sorted(g)[0]):
    k=max((kind(p) for p in g),key=["tickets","code","staffage","tools"].index)
    if len(g)>100:no.update({p:f"belongs to a set of {len(g)}" for p in g});continue
    if not packs[k] or len(packs[k][-1])+len(g)>100:packs[k].append([])
    packs[k][-1]+=g
print(time.strftime("%T"),m,len(Q),"looked at,",sum(len(x) for v in packs.values() for x in v),"go;",dict(collections.Counter(re.sub(r"(waits for|name|belongs|live once had it|already in|held folder).*",r"\1 …",w) for w in no.values())))
for k in("tickets","tools","code","staffage"):
    for g in packs[k]:
        i=1
        while glob.glob(L+f"{m}-free-{k}-{i}-stage*"):i+=1
        D=L+f"{m}-free-{k}-{i}-stage/"
        for p in g:q=D+"tree/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"wb").write(X[p])
        json.dump({"version":1,"id":f"{m}-free-{k}-{i}","lane":"agent","after":[],"title":f"New files of g1-{m} that its sync cannot send, {k}","bases":{p:None for p in g},"deletes":[]},open(D+"part","w",encoding="utf8"),ensure_ascii=False,indent=1);os.rename(D+"part",D+"stage.json");print("STAGE",f"{m}-free-{k}-{i}-stage",len(g),"files",sum(len(X[p]) for p in g)>>10,"KiB")
for p,w in list(no.items())[:25]:print("  stays",w[:110],"|",p[-80:])

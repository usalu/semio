"""Fetches a list of files that live names but lacks (change-sets' `rust-gaps-open.txt`, kinds and importers in `rust-gaps-on-live.tsv`), read-only, one machine after another. The version of the machine that last sent the importing file wins; without one, a version all machines share. All other cases are listed for a decision. Every version is saved. Arguments: list, table, name of the new stage."""
import base64,collections,glob,hashlib,json,os,re,subprocess,sys,time
root="/Users/ueli/Documents/semio/";S=os.path.expanduser("~/.local/share/semio/");os.chdir(root);os.environ["SEMIO_REPO_SELF_REINSTALL"]="off";sha=lambda b:hashlib.sha256(b).hexdigest()
P=[p for p in open(sys.argv[1],encoding="utf-8").read().split("\n") if p and not os.path.exists(p)];name=sys.argv[3];by=collections.defaultdict(set)
for l in open(sys.argv[2],encoding="utf-8"):
    c=l.rstrip("\n").split("\t")
    if len(c)>=3: by[c[1]].add(c[2])
bad=[p for p in P if os.path.isabs(p) or p.startswith("..") or len(p)>256 or re.search(r"^\.env|secret|credential|\.pem$|\.key$|\.sqlite$",os.path.basename(p))];P=[p for p in P if p not in bad];mesh=[p for p in P if "/🔁️replica/🥾️entry/" in p or "/🔁️replica/🧷️sidecars/" in p];P=[p for p in P if p not in mesh];print("start program or sidecar files, not fetched, for the main session:",mesh)
I={i for p in P for i in by[p]};last={};first={}
for s in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in s: continue
    o=s.split("/")[6]
    for l in open(s,encoding="utf-8",errors="replace"):
        m=re.search(r'"path":"((?:[^"\\]|\\.)*)"',l)
        if m and m[1] in I and '"operation":"put"' in l:
            t=int(re.search(r'"hlc":"(\d+)',l)[1])/1000
            if t>last.get(m[1],(0,))[0]: last[m[1]]=(t,o)
def ask(m,Q):
    if not Q: return {},[]
    try:
        t=subprocess.run(["lockf","-k","/private/tmp/claude-501/s/520699792670/scratchpad/mesh.lock","repo","fleet","mesh","call",m,"read","--json","--language=en","--input=-"],input=json.dumps({"paths":Q},ensure_ascii=False).encode(),capture_output=True,timeout=300).stdout.decode(errors="replace");rows=json.JSONDecoder().raw_decode(t[t.index('{"ok"'):])[0]["result"]["rows"];assert len(rows)==len(Q);g={};e=[]
        for p,x in zip(Q,rows):
            if "sha256" in x: b=base64.b64decode(x["base64"]);assert sha(b)==x["sha256"];g[p]=(b,x["mtimeMs"]/1000)
            elif x.get("error")!="missing": e.append((p,x.get("error")))
        return g,e
    except Exception as x:
        if len(Q)==1: return {},[(Q[0],type(x).__name__)]
        time.sleep(1);h=len(Q)//2;a,b=ask(m,Q[:h]),ask(m,Q[h:]);return {**a[0],**b[0]},a[1]+b[1]
V=collections.defaultdict(dict);E={}
for m in [f"g1-m{i:02}" for i in(1,2,3,6,7,8,10,11,14,15,16,17,18,20,21,22)]:
    g,e=ask(m,P[:1])
    if any(x[1] not in("too-large",) for x in e): E[m]="no answer";print(time.strftime("%T"),m,"no answer",e[:1],flush=True);continue
    for i in range(1,len(P),50): a=ask(m,P[i:i+50]);g.update(a[0]);e+=a[1]
    for p,x in g.items(): V[p][m]=x;f=S+name+"-versions/"+m+"/"+p;os.makedirs(os.path.dirname(f),exist_ok=True);open(f,"wb").write(x[0])
    if e: E[m]=e
    print(time.strftime("%T"),m,"has",len(g),"other errors",dict(collections.Counter(x[1] for x in e)),flush=True)
take,open_,why={},{},collections.Counter()
for p in P:
    v=V.get(p,{});s={last[i][1] for i in by[p] if i in last};own={sha(v[o][0]) for o in s if o in v};alls={sha(x[0]) for x in v.values()}
    if not v: why["on no machine"]+=1;open_[p]="on no machine";continue
    if len(alls)==1: take[p]=next(iter(v.values()));why["one version"]+=1
    elif len(own)==1: take[p]=next(v[o] for o in s if o in v);why["sender of the importer, others differ"]+=1
    else: why["undecided"]+=1;open_[p]="undecided: "+", ".join(f"{m} {sha(x[0])[:8]} {time.strftime('%d. %H:%M',time.localtime(x[1]))}" for m,x in v.items())+"; importer from "+",".join(s or {"unknown"})
dead=set()
for i in range(0,len(take),80): dead|=set(filter(None,subprocess.run(["git","--no-optional-locks","-c","core.quotepath=off","log","--diff-filter=D","--name-only","--format=","--since=2026-11-01","--",*list(take)[i:i+80]],capture_output=True,text=True).stdout.split("\n")))
for p in dead&set(take): del take[p];open_[p]="deleted before in git"
for p,(b,t) in take.items(): f=S+name+"/tree/"+p;os.makedirs(os.path.dirname(f),exist_ok=True);open(f,"wb").write(b)
os.makedirs(S+name,exist_ok=True);json.dump({"version":1,"id":name,"lane":"agent","title":"Files and embedded data that live's Rust code names but the workers that wrote them could not publish","bases":{p:None for p in take},"deletes":[]},open(S+name+"/stage.json","w",encoding="utf-8"),ensure_ascii=False,indent=1)
json.dump({"open":open_,"errors":E,"refused":bad,"from":{p:sorted(V[p]) for p in take}},open(S+name+"-report.json","w",encoding="utf-8"),ensure_ascii=False,indent=1)
print(time.strftime("%T"),"asked",len(P),"taken",len(take),"bytes",sum(len(x[0]) for x in take.values()),dict(why),"deleted before",len(dead),"not asked for",bad)

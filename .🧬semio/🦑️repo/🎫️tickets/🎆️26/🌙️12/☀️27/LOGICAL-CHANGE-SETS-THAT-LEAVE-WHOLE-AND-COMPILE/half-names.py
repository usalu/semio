"""🪢️ Counts arrivals that break a NAME: the file an import leads to is there, but does not export what is imported. Two forms: the arriving source asks for a name its target lacks, or the arriving target drops a name an importer on live still asks for. Replays the journals; the state of a path at a moment is its last put before, else the base of its first put after, else the file on live. TypeScript only, relative imports only, `export *` followed. A lower bound of "does not compile": types of values, Rust and packages are not judged. Missing files are half-sets.py's part and are not counted here.
Usage: python3 -I half-names.py "YYYY-MM-DD HH:MM" "YYYY-MM-DD HH:MM" [out.tsv]"""
import bisect,collections,concurrent.futures,functools,glob,json,os,posixpath as pp,re,subprocess,sys,time
R="/Users/ueli/Documents/semio/";S="/Users/Shared/semio-store/v1/";M=lambda t:time.mktime(time.strptime(t,"%Y-%m-%d %H:%M"));A,B=M(sys.argv[1]),M(sys.argv[2]);GRACE=60
TS=re.compile(r"\.(ts|tsx|mts)$");SKIP=re.compile(r"(^|/)(🧪️tests/🧫️fixtures|📤️dist|dist|target|node_modules|🤖️generated|🗑️generated)(/|$)|^\.")
H=collections.defaultdict(list);J=[]
for f in glob.glob(S+"origins/*/segments/*.jsonl"):
    if "/._" in f or os.path.getmtime(f)<A-86400:continue
    o=f.split("/")[-3]
    for l in open(f,"rb"):
        if b'"path":".' in l[:200] or not(b'.ts"' in l or b'.tsx"' in l or b'.mts"' in l):continue
        try:r=json.loads(l)
        except ValueError:continue
        p=r.get("path") or ""
        if not TS.search(p) or SKIP.search(p) or r.get("operation") not in("put","delete"):continue
        H[p].append((int(r["hlc"][:13])/1000,r.get("sha256") if r["operation"]=="put" else None,r.get("base"),o))
for v in H.values():v.sort(key=lambda x:x[0])
@functools.lru_cache(60000)
def blob(s):
    try:return open(f"{S}blobs/{s[:2]}/{s}",encoding="utf8").read()
    except(OSError,UnicodeDecodeError):return None
@functools.lru_cache(60000)
def live(p):
    try:return open(R+p,encoding="utf8").read()
    except(OSError,UnicodeDecodeError):return None
T0=time.time();step=lambda w:print(f"[{time.time()-T0:.0f} s] {w}",file=sys.stderr,flush=True)
def fetch(f,X):
    with concurrent.futures.ThreadPoolExecutor(12) as pool:list(pool.map(f,X))
def at(p,t):
    v=H.get(p)
    if v:
        i=bisect.bisect_right([x[0] for x in v],t)
        if i:return blob(v[i-1][1]) if v[i-1][1] else None
        return blob(v[0][2]) if v[0][2] else None
    return live(p)
clean=lambda t:re.sub(r"/\*.*?\*/|(?m-s:^[^\S\n]*//.*$)"," ",t,flags=re.S)
IM=re.compile(r'''(?:^|[\n;}])\s*(import|export)\s+(type\s+)?(?:[\w$]+\s*,\s*)?\{([^{}]*)\}\s*from\s*["'](\.{1,2}/[^"'\n]+)["']''');DECL=re.compile(r"(?:^|[\n;}])\s*export\s+(?:declare\s+)?(?:default\s+)?(?:async\s+)?(?:abstract\s+)?(?:const\s+enum|const|let|var|function|class|type|interface|enum|namespace)\s*\*?\s*(\{[^=]*\}|\[[^=]*\]|[A-Za-z_$][\w$]*)");LIST=re.compile(r"(?:^|[\n;}])\s*export\s+(?:type\s+)?\{([^{}]*)\}");STAR=re.compile(r'''(?:^|[\n;}])\s*export\s+(?:type\s+)?\*\s*(?:as\s+([\w$]+)\s*)?from\s*["']([^"'\n]+)["']''')
@functools.lru_cache(60000)
def imports(t):return [(re.sub(r"^type\s+","",x.strip()).split(" as ")[0].strip(),s.split("?")[0]) for _,_,b,s in IM.findall(clean(t)) for x in b.split(",") if x.strip()]
@functools.lru_cache(60000)
def own(t):
    t=clean(t);n=set()
    for d in DECL.findall(t):n|=set(re.findall(r"[A-Za-z_$][\w$]*",d))
    for m in re.finditer(r"(?:^|[\n;}])\s*export\s+(?:const|let|var)\s+([^=;]+=[^;\n]*(?:,\s*[A-Za-z_$][\w$]*\s*=[^;\n]*)+)",t):n|=set(re.findall(r"([A-Za-z_$][\w$]*)\s*=",m[1]))
    for b in LIST.findall(t):n|={re.sub(r"^type\s+","",x.strip()).split(" as ")[-1].strip() for x in b.split(",") if x.strip()}
    if re.search(r"export\s+default\b",t):n.add("default")
    s=STAR.findall(t);return n|{a for a,_ in s if a},[q for a,q in s if not a]
def has(p,name,t,seen=()):
    x=at(p,t)
    if x is None:return None
    n,stars=own(x)
    if name in n or re.search(r"(?m)^\s*export\b[^\n]*\b"+re.escape(name)+r"\b",x):return True
    for q in stars:
        if not q.startswith("."):return None
        y=pp.normpath(pp.join(pp.dirname(p),q))
        if y in seen:continue
        z=has(y,name,t,(*seen,p))
        if z or z is None:return z
    return False
def lacks(p,t,only=None):
    x=at(p,t);out=set()
    if x is None:return out
    for name,spec in imports(x):
        q=pp.normpath(pp.join(pp.dirname(p),spec))
        if (only is None or q in only) and TS.search(q) and has(q,name,t) is False:out.add((p,name,q))
    return out
puts=[(t,p,s,o) for p,v in H.items() for t,s,_,o in v if s and A<=t<B];puts.sort();rows={};step(f"{len(puts)} puts, {len(H)} paths");fetch(blob,{s for _,_,s,_ in puts}|{v[i-1][1] or "" if i else v[0][2] or "" for v in H.values() for i in [bisect.bisect_right([x[0] for x in v],A)] if any(A<=x[0]<B for x in v)});Q={pp.normpath(pp.join(pp.dirname(p),q)) for _,p,s,_ in puts for _,q in imports(blob(s) or "")};fetch(live,Q-set(H));step("texts read")
for t,p,s,o in puts:
    before=lacks(p,t-.001)
    for k in lacks(p,t+GRACE)-before:rows.setdefault(k,(t,o,"asks"))
step("asks done");gone=collections.defaultdict(list)
for t,p,s,o in puts:
    a,b=at(p,t-.001),blob(s)
    if a and b:
        d=own(a)[0]-own(b)[0]
        if d and not own(b)[1]:gone[p].append((t,o,d))
if gone:
    names=subprocess.run(["git","-c","core.fsmonitor=false","-c","core.quotepath=off","ls-files","-z","*.ts","*.tsx"],cwd=R,capture_output=True,env={**os.environ,"GIT_OPTIONAL_LOCKS":"0"}).stdout.decode().split("\0");files={f for f in names if f and not SKIP.search(f)}|set(H)
    who=collections.defaultdict(set);step(f"{len(gone)} targets lost names, {len(files)} files to look through");fetch(live,files);step("files read");tail={p.split("/")[-2] for p in gone}|{pp.splitext(pp.basename(p))[0] for p in gone if not pp.basename(p).startswith("🟦")}
    for f in files:
        x=live(f)
        if not any(y and any(w in y for w in tail) for y in {x,*(blob(v[1]) for v in H.get(f,()) if v[1])}):continue
        for y in {x,*(blob(v[1]) for v in H.get(f,()) if v[1])}:
            if y:
                for _,spec in imports(y):
                    q=pp.normpath(pp.join(pp.dirname(f),spec))
                    if q in gone:who[q].add(f)
    for p,L in gone.items():
        for t,o,d in L:
            for f in who[p]:
                for k in lacks(f,t+GRACE,{p})-lacks(f,t-.001,{p}):
                    if k[1] in d:rows.setdefault(k,(t,o,"drops"))
def whole(k,t):
    p,name,q=k;x=at(p,t);return x is None or (name,q) not in {(n,pp.normpath(pp.join(pp.dirname(p),s))) for n,s in imports(x)} or has(q,name,t) is not False
sets={}
for k,(t,o,form) in rows.items():
    ends=sorted(x[0] for z in(k[0],k[2]) for x in H.get(z,()) if x[0]>t+GRACE);e=next((x for x in ends if whole(k,x)),None);sets.setdefault((o,form,int(t//300),k[2]),[]).append((t,e,k))
now=time.time();n=len(puts);bad={(o,int(t*1000)) for t,o,_ in rows.values()};L=sorted((e or now)-t for g in sets.values() for t,e,_ in g[:1])
print(f"{sys.argv[1]} to {sys.argv[2]}: {n} TypeScript puts, {len(bad)} broke a name for over a minute ({100*len(bad)/max(1,n):.1f} %), {len(sets)} different breaks, {len(rows)} names; middle {L[len(L)//2]/60 if L else 0:.0f} min; open now {sum(1 for g in sets.values() if any(e is None for _,e,_ in g))}; forms {dict(collections.Counter(k[1] for k in sets))}; by machine {collections.Counter(k[0] for k in sets).most_common(8)}")
if len(sys.argv)>3:
    with open(sys.argv[3],"w",encoding="utf8") as h:
        for (o,form,_,q),g in sorted(sets.items(),key=lambda x:x[1][0][0]):
            t=g[0][0];e=None if any(x[1] is None for x in g) else max(x[1] for x in g);h.write("\t".join([time.strftime("%d %H:%M:%S",time.localtime(t)),o,form,"open" if e is None else str(int(e-t)),",".join(sorted({k[1] for _,_,k in g})),q," | ".join(sorted({k[0] for _,_,k in g}))])+"\n")

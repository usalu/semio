"""🗃️ Sorts the files g1-m03 works on again in every round and has never sent: what git ever held at their path or anywhere, what live has instead, what names them. Reads only (git log, live, journals, the saved copy on the hub); writes the tables beside itself.
Usage: nice -n 19 python3 -I g1-m03-old-files.py <rows.json of publish-reasons.py>"""
import collections,difflib,glob,hashlib,json,os,re,sqlite3,subprocess,sys,time,zlib
HERE=os.path.dirname(os.path.abspath(__file__));R=os.path.expanduser("~/Documents/semio/");L=os.path.expanduser("~/.local/share/semio/");B="/Users/Shared/semio-store/v1/"
FW="🧰️framework/🔨️modules";ST="🎓️teaching/🏛️architecture/🧍️staffage"
rows={p:(t,b,s,r) for r,v in json.load(open(sys.argv[1])).items() for p,t,b,s in v}
db=sqlite3.connect(f"file:{L}m03-unsent.sqlite?mode=ro",uri=True)
for r,v in json.load(open(L+"m03-reasons.json")).items():
    for p in v:
        if p not in rows:
            s,b,t=db.execute("select sha256,bytes,mtime_ms from files where path=?",(p,)).fetchone();rows[p]=(t,b,s,r)
def text_of(sha):
    hit=db.execute("select z from texts where sha256=?",(sha,)).fetchone()
    if hit:
        for unpack in(zlib.decompress,lambda z:z):
            data=unpack(hit[0]) if unpack is not zlib.decompress or hit[0][:1]==b"x" else None
            if data is not None and hashlib.sha256(data).hexdigest()==sha:return data
    for file in(f"{L}m03-waiting-texts/{sha}",f"{B}blobs/{sha[:2]}/{sha}"):
        if os.path.isfile(file):
            data=open(file,"rb").read()
            if hashlib.sha256(data).hexdigest()==sha:return data
    return None
texts={p:text_of(v[2]) for p,v in rows.items()}
blob=lambda d:hashlib.sha1(b"blob %d\0"%len(d)+d).hexdigest()
def git(*a):
    return subprocess.run(["git","--no-optional-locks","-c","core.fsmonitor=false","-c","core.quotepath=false","-C",R,*a],capture_output=True,text=True,timeout=50,check=True).stdout
hist=collections.defaultdict(list);atblob=collections.defaultdict(set);commit=None
for area in(FW,ST,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12"):
    try:out=git("log","--no-renames","--raw","--no-abbrev","--format=%x01%h %cI","--",area)
    except subprocess.TimeoutExpired:print("git log over 50 s:",area,file=sys.stderr);continue
    for line in out.splitlines():
        if line.startswith("\x01"):commit=line[1:].split(" ")
        elif line.startswith(":"):
            meta,path=line.split("\t",1);_,_,old,new,status=meta[1:].split(" ")
            hist[path].append((commit[0],commit[1],status,old,new))
            if new.strip("0"):atblob[new].add(path)
folders_in_git={os.path.dirname(p) for p in hist}
SKIP={".git","node_modules",".cache","target","🗑️generated","dist"}
sizes={v[1] for v in rows.values()};live_same=collections.defaultdict(list);tails=collections.defaultdict(list);live_sources=[]
for top,dirs,files in os.walk(R[:-1]):
    dirs[:]=[d for d in dirs if d not in SKIP and d!="🎫️tickets"]
    for name in files:
        full=os.path.join(top,name);path=full[len(R):]
        if path.startswith((FW,ST,"🧰️framework/🛍️products/🦑️repo")):
            tails["/".join(path.split("/")[-3:])].append(path);tails["/".join(path.split("/")[-2:])].append(path)
            if re.search(r"\.(ts|tsx|mts|mjs|js|rs|json|toml|py)$",name):live_sources.append(path)
        try:size=os.lstat(full).st_size
        except OSError:continue
        if size in sizes and size>=64 and not os.path.islink(full):
            live_same[hashlib.sha256(open(full,"rb").read()).hexdigest()].append(path)
named=collections.defaultdict(set)
literal=re.compile(rb"""["'`]((?:\.\.?/|[^"'`\n:*?<>|]*/)[^"'`\n:*?<>|]*)["'`]""")
for source in live_sources:
    try:data=open(R+source,"rb").read()
    except OSError:continue
    if len(data)>2_000_000:continue
    for hit in literal.finditer(data):
        ref=hit.group(1).decode("utf8","replace").split("?")[0]
        base=os.path.normpath(os.path.join(os.path.dirname(source),ref))
        for target in(base,base+".ts",base+".tsx",base+"/🟦️.ts",base+"/index.ts",os.path.normpath(ref)):
            if target in rows:named[target].add(source)
folders={os.path.dirname(p) for p in rows};journal=collections.defaultdict(dict)
for f in glob.glob(B+"origins/*/segments/*.jsonl"):
    origin=f.split("/")[-3]
    for line in open(f,encoding="utf8",errors="replace"):
        i=line.find('"path":"')
        if i<0:continue
        p=line[i+8:line.find('"',i+8)];d=os.path.dirname(p)
        if d in folders:
            try:e=json.loads(line)
            except ValueError:continue
            if p not in journal[d] or journal[d][p][0]<e["hlc"]:journal[d][p]=(e["hlc"],origin,e["operation"])
day=lambda ms:time.strftime("%d.%m %H:%M",time.localtime(ms/1000))
def similar(data,path):
    try:other=open(R+path,"rb").read()
    except OSError:return 0
    if not data or max(len(data),len(other))>300_000:return 1.0 if data==other else 0
    return difflib.SequenceMatcher(None,data.splitlines(),other.splitlines(),autojunk=False).ratio()
def live_tests(path):
    module=path.split("/🧪️tests/")[0] if "/🧪️tests/" in path else os.path.dirname(path)
    found=[os.path.getmtime(os.path.join(a,f))*1000 for a,_,fs in os.walk(R+module+"/🧪️tests") for f in fs]
    return max(found) if found else None
out=[]
for p,(t,b,s,reason) in sorted(rows.items()):
    data=texts[p];folder=os.path.dirname(p);area="staffage" if p.startswith(ST+"/") else "framework" if p.startswith("🧰️framework/") else "other"
    there=os.path.isfile(R+p);same_here=there and hashlib.sha256(open(R+p,"rb").read()).hexdigest()==s
    h=hist.get(p,[]);gone=next((x for x in h if x[2]=="D"),None) if h and h[0][2]=="D" else None
    oid=None if data is None else blob(data);committed=oid is not None and any(oid in(x[4],x[3]) for x in h)
    moved=sorted(atblob.get(oid,set())-{p}) if oid and b>=64 else []
    elsewhere=[q for q in live_same.get(s,[]) if q!=p]
    alike=[]
    if data is not None and not elsewhere:
        cand=tails.get("/".join(p.split("/")[-3:]),[]) or tails.get("/".join(p.split("/")[-2:]),[])
        if len(cand)<=40:alike=sorted(((similar(data,q),q) for q in cand if q!=p),reverse=True)[:1]
    alike=[(r,q) for r,q in alike if r>=0.5]
    deleted_beside=sorted(q for q,(_,_,op) in journal.get(folder,{}).items() if op=="delete")
    test=live_tests(p)
    missing_and_named=not there and bool(named.get(p))
    young=t>=time.mktime((2026,12,28,0,0,0,0,0,-1))*1000
    successor=elsewhere[0] if elsewhere else next((q for q in moved if os.path.isfile(R+q)),"") or (f"{alike[0][1]} ({alike[0][0]:.0%} of lines)" if alike else "")
    known_old=committed or bool(elsewhere) or (oid is not None and bool(moved))
    if there:part,why="c","live holds the path"+(" with the same bytes" if same_here else " with other bytes")
    elif data is None:part,why="c","saved text not readable"
    elif missing_and_named:part,why="c","a live file names it and it is missing"
    elif young:part,why="c","written since 28 December"
    elif area=="staffage":part,why=("b","the same bytes "+("are on live elsewhere" if elsewhere else "were committed")) if known_old and os.path.isdir(R+folder) else ("c","staffage text that neither git nor live holds" if not known_old else "staffage asset folder not on live")
    elif not known_old:part,why="c",("git deleted the path, but these bytes were never committed" if gone else "these bytes are nowhere in git or on live")
    elif os.path.isdir(R+folder):part,why="b","old text: "+("on live elsewhere" if elsewhere else "committed before")
    elif area=="framework":part,why="a","folder gone; old text: "+("on live elsewhere" if elsewhere else "committed before")
    else:part,why="c","folder gone outside the framework tools"
    out.append(dict(part=part,area=area,reason=reason[:2],path=p,bytes=b,written=day(t),sha256=s,folder_on_live="yes" if os.path.isdir(R+folder) else "no",git_at_path=(f"deleted {gone[0]} {gone[1][:10]}" if gone else f"last {h[0][2]} {h[0][0]} {h[0][1][:10]}" if h else "never"),folder_in_git="yes" if folder in folders_in_git else "no",bytes_committed="at this path" if committed else "elsewhere" if moved else "no",successor=successor,named_by_live=" ".join(sorted(named.get(p,[]))[:2]),journal_deletes_in_folder=len(deleted_beside),live_tests="none" if test is None else "newer" if test>t else "older",why=why))
for part in "abc":
    pick=[r for r in out if r["part"]==part]
    with open(f"{HERE}/g1-m03-old-files-{part}.tsv","w",encoding="utf8") as h:
        h.write("\t".join(out[0])+"\n")
        for r in pick:h.write("\t".join(str(v).replace("\t"," ") for v in r.values())+"\n")
json.dump(out,open(sys.argv[1]+".sorted","w"),ensure_ascii=False)
C=collections.Counter
print(len(out),C(r["part"] for r in out),C((r["part"],r["area"]) for r in out))
for k,n in C((r["part"],r["why"]) for r in out).most_common():print(n,k)

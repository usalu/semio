"""🐘️ Which of g1-m03's files above 1 MiB, that its gate does not hand out, does the hub hold already? For the set-aside ones the checksum is known: compared by checksum (proof). For the tree files only path, size and time are known: compared by those (less than proof). Looks in the store, live, git's history of the path, and every older copy below ~/.local/share/semio.
Usage: nice python3 -I large-elsewhere.py"""
import collections,csv,glob,hashlib,json,os,sqlite3,subprocess,time
C=os.path.dirname(os.path.abspath(__file__))+"/";R="/Users/ueli/Documents/semio/";L=os.path.expanduser("~/.local/share/semio/");B="/Users/Shared/semio-store/v1/blobs/"
d=sqlite3.connect(f"file:{L}m03-lost.sqlite?mode=ro",uri=True);S=[r for r in d.execute("select path,bytes,sha256,written_ms from rounds where not exists(select 1 from texts t where t.sha256=rounds.sha256)")]
S=[r for r in S if not os.path.isfile(f"{B}{r[2][:2]}/{r[2]}")]
F=json.load(open(L+"m03-full.json"))["files"];T=[p for p, in sqlite3.connect(f"file:{L}m03-unsent.sqlite?mode=ro",uri=True).execute("select path from left_out where why like 'above%'")];T=[p for p in T if p in F]
want={r[2] for r in S};size={r[1] for r in S};bysize=collections.defaultdict(list)
for p in T:bysize[F[p][0]].append(p)
by=collections.defaultdict(list);sh=collections.defaultdict(list);tops=[x for x in sorted(os.listdir(L)) if os.path.isdir(L+x) and not x.startswith("rce-logs")]
for top in tops:
    for a,ds,fs in os.walk(L+top):
        for f in fs:
            q=a+"/"+f
            try:n=os.path.getsize(q)
            except OSError:continue
            if n in size:
                s=hashlib.sha256(open(q,"rb").read()).hexdigest()
                if s in want:sh[s].append(q[len(L):])
            for p in bysize.get(n,()):
                if q.endswith("/"+p) or len(f)==64:by[p].append((q[len(L):],os.path.getmtime(q)*1000))
J=collections.defaultdict(list)
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"bytes":')
        if i<0:continue
        n=l[i+8:i+20].split(",")[0].split("}")[0]
        if n.isdigit() and int(n) in bysize:
            try:e=json.loads(l)
            except ValueError:continue
            if e.get("path") in bysize[int(n)]:J[e["path"]].append((e["hlc"],e["sha256"]))
M={}
for r in(json.loads(l) for l in open(L+"unpublished-edits-2026-12-23-full/g1-m03.jsonl",encoding="utf8")):M[r["path"]]=r
print("set-aside without bytes on the hub",len(S));[print("  ",("FOUND "+sh[s][0][:90]) if sh[s] else "not here",n,p[-90:]) for p,n,s,_ in S]
out=collections.Counter()
for p in T:
    n,t=F[p];g=subprocess.run(["git","-c","core.fsmonitor=false","ls-tree","-l","HEAD","--",p],capture_output=True,text=True,cwd=R).stdout.split("\t")[0].split();k="live, same size" if os.path.isfile(R+p) and os.path.getsize(R+p)==n else "older copy, same path and size" if by[p] else "published once with this size" if J[p] else "git HEAD, same size" if g and g[-1]==str(n) else "nowhere";out[k]+=1
    m=M.get(p);print(k,"|",n,time.strftime("%d %b %H:%M",time.localtime(t/1000)),"| 23 Dec record:",(m["state"],m.get("size")) if m else None,"|",p[-88:])
print(dict(out))

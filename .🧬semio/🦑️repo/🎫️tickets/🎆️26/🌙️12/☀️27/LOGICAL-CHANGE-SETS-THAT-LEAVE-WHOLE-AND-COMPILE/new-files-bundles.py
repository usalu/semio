"""📖️ One reading bundle per new TypeScript file of g1-m03 in library/build and library/caching: its text, every lost text that imports it (the lines that use its names, newest text first), whether that caller stands on live, and the live files that hold the longest words of its body. For a reader who answers: superseded by which live file, user removed on live, needed, or undecided.
Usage: python3 -I new-files-bundles.py <parts>"""
import csv,collections,os,re,sqlite3,sys,zlib
C=os.path.dirname(os.path.abspath(__file__))+"/";R="/Users/ueli/Documents/semio/";L=os.path.expanduser("~/.local/share/semio/");os.chdir(R);O=L+"m03-new-bundles/";os.makedirs(O,exist_ok=True)
r=[x for x in list(csv.reader(open(C+"m03-new-files-sorted.tsv",encoding="utf8"),delimiter="\t",quoting=csv.QUOTE_NONE))[1:] if x[1] in("ts","mjs","mts") and("📚️library/🏗️build" in x[2] or "📚️library/⚡️caching" in x[2])]
U=sqlite3.connect("file:"+L+"m03-unsent.sqlite?mode=ro",uri=True);D=sqlite3.connect("file:"+L+"m03-lost.sqlite?mode=ro",uri=True);text=lambda d,t,p:[zlib.decompress(z).decode("utf8","replace") for z, in d.execute(f"select z from {t} join texts using(sha256) where path=?",(p,))]
live={}
for top in("🧰️framework",):
    for a,ds,fs in os.walk(top):
        ds[:]=[x for x in ds if x not in("node_modules","target","dist","🗑️generated",".cache")]
        for f in fs:
            if f.endswith((".ts",".mjs",".mts",".tsx")):live[os.path.join(a,f)]=open(os.path.join(a,f),encoding="utf8",errors="replace").read()
W=re.compile(r"[A-Za-z_][\w.\-]{10,}");ix=collections.defaultdict(set)
for p,t in live.items():
    for w in set(W.findall(t)):ix[w].add(p)
n=int(sys.argv[1]);out=[[] for _ in range(n)];size=[0]*n
for x in sorted(r,key=lambda x:-int(x[9])):
    p=x[2];t=text(U,"files",p)[0];N=set(re.findall(r"export (?:async )?(?:function|const|class|type|interface) (\w+)",t));B=[f"### FILE {p}\n```ts\n{t[:9000]}\n```"]
    for q in filter(None,x[4].split("; ")):
        T=text(D,"rounds",q);base=os.path.dirname(p).split("/")[-1];ls=[]
        for s in T:
            for i,l in enumerate(s.split("\n"),1):
                if any(re.search(r"\b"+re.escape(k)+r"\b",l) for k in N) or base in l:
                    if l.strip()[:220] not in ls:ls.append(l.strip()[:220])
        B.append(f"CALLER {q} | on live: {'yes' if os.path.exists(q) else 'NO'} | saved texts {len(T)}\n"+"\n".join("  "+l for l in ls[:10]))
    s=collections.Counter()
    for w in {w for w in W.findall(t) if len(ix[w])<=6}:
        for q in ix[w]:s[q]+=1
    B.append("LIVE FILES THAT SHARE RARE WORDS\n"+"\n".join(f"  {k} {q}" for q,k in s.most_common(5)));b="\n".join(B);k=size.index(min(size));out[k].append(b);size[k]+=len(b)
for k,b in enumerate(out):open(f"{O}part-{k+1}.md","w",encoding="utf8").write("\n\n".join(b));print(k+1,len(b),"files",size[k],"characters")

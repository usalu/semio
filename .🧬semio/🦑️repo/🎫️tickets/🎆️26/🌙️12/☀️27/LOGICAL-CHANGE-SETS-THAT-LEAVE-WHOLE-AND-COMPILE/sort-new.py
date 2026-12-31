"""🧭️ First pass over the new files of g1-m03 (m03-unsent.sqlite, not on live, neither ticket nor the sync's replica folder). Per file: does live name it (its path tail or a name it exports)? Does a lost text of g1-m03 import it, and then which judged change has that text? A test: is what it imports on live, among the new files, or nowhere? Writes m03-new-files-sorted.tsv, grouped by the lowest folder that holds at least three of them. Reads the hub only; says nothing about whether live does the same in another form: a reader must.
Usage: python3 -I sort-new.py"""
import collections,csv,glob,os,re,sqlite3,zlib
C=os.path.dirname(os.path.abspath(__file__))+"/";R="/Users/ueli/Documents/semio/";L=os.path.expanduser("~/.local/share/semio/");os.chdir(R);d=sqlite3.connect("file:"+L+"m03-unsent.sqlite?mode=ro",uri=True);N={}
new=set(open(C+"m03-new-files.txt",encoding="utf8").read().split("\n"))
for p,z in d.execute("select path,z from files join texts using(sha256)"):
    if p in new and "🎫️tickets" not in p and not os.path.exists(p):N[p]=zlib.decompress(z).decode("utf8","replace")
esc=lambda s:s.split("?")[0]
def imports(p,t):
    out=set()
    for s in re.findall(r"""(?:from|import|import\(|new URL\()\s*["'](\.{1,2}/[^"'\n]+)["']""",t):out.add(os.path.normpath(os.path.join(os.path.dirname(p),esc(s))))
    for s in re.findall(r"""include_(?:str|bytes)!\(\s*"([^"]+)"|#\[path\s*=\s*"([^"]+)"\]""",t):out.add(os.path.normpath(os.path.join(os.path.dirname(p),s[0] or s[1])))
    return out
O=sqlite3.connect("file:"+L+"m03-lost.sqlite?mode=ro",uri=True);by=collections.defaultdict(set);I={p:imports(p,t) for p,t in N.items()}
for p,z in O.execute("select path,z from rounds join texts using(sha256)"):
    if p.endswith((".ts",".tsx",".mjs",".mts",".rs")) and "🎫️tickets" not in p:
        for q in imports(p,zlib.decompress(z).decode("utf8","replace")):
            if q in N:by[q].add(p)
for p,i in I.items():
    for q in i:
        if q in N:by[q].add(p)
J={x[0]:x for x in list(csv.reader(open(C+"lost-changes-judged.tsv",encoding="utf8"),delimiter="\t",quoting=csv.QUOTE_NONE))[1:]};F=collections.defaultdict(set)
for f in glob.glob(L+"m03-lost-changes/[0-9]*.md"):
    for l in open(f,encoding="utf8"):
        if l.startswith("## "):F[l[3:].strip()].add(os.path.basename(f)[:3])
test=lambda p:"🧪️" in p or ".test." in p or "🧫️" in p;exp={p:set(re.findall(r"^export (?:async )?(?:function|const|class|type|interface) (\w{8,})",t,re.M)) for p,t in N.items() if p.endswith((".ts",".mts",".mjs"))};names={n for s in exp.values() for n in s};used=collections.defaultdict(set)
if names:
    W=re.compile(r"\b\w{8,}\b")
    for top in("🧰️framework","✏️s","🎓️teaching"):
        for r,ds,fs in os.walk(top):
            ds[:]=[x for x in ds if x not in("node_modules","target","dist","🗑️generated",".cache","🎫️tickets")]
            for f in fs:
                if f.endswith((".ts",".tsx",".mjs",".mts")):
                    for n in names&set(W.findall(open(os.path.join(r,f),encoding="utf8",errors="replace").read())):used[n].add(os.path.join(r,f))
G=collections.Counter()
for p in N:
    q=os.path.dirname(p).split("/")
    for i in range(3,len(q)+1):G["/".join(q[:i])]+=1
rows=[]
for p,t in N.items():
    q=os.path.dirname(p).split("/");g=next(("/".join(q[:i]) for i in range(len(q),2,-1) if G["/".join(q[:i])]>=3),"/".join(q[:3]));u={x for x in by[p]};c={k for x in u for k in F.get(x,())};live={x for n in exp.get(p,()) for x in used.get(n,())}
    gone=[x for x in I[p] if not os.path.exists(x) and x not in N];miss=[x for x in I[p] if x in N]
    k="test" if test(p) else p.rsplit(".",1)[-1]
    rows.append((g,k,p,len(live),"; ".join(sorted(x for x in u if x not in N))[:300],"; ".join(f"{a}({J[a][1]}{J[a][2]})" for a in sorted(c) if a in J),len([x for x in I[p] if os.path.exists(x)]),len(miss),len(gone),t.count("\n")))
rows.sort()
with open(C+"m03-new-files-sorted.tsv","w",encoding="utf8") as h:print("group","kind","path","live files that use a name it exports","lost texts that import it","judged changes","imports on live","imports among the new","imports nowhere","lines",sep="\t",file=h);[print(*r,sep="\t",file=h) for r in rows]
print("files",len(rows),"| kinds",collections.Counter(r[1] for r in rows).most_common(8));print("live uses a name of",sum(r[3]>0 for r in rows),"| a lost text imports",sum(bool(r[4]) for r in rows),"| tied to a judged change",sum(bool(r[5]) for r in rows))
g=collections.defaultdict(lambda:[0,0,0,0,set()])
for r in rows:x=g[r[0]];x[0]+=1;x[1]+=r[1]!="test";x[2]+=r[9];x[3]+=r[3]>0;x[4]|=set(filter(None,r[5].split("; ")))
for k,v in sorted(g.items(),key=lambda x:-x[1][1])[:45]:print(v[0],"files,",v[1],"no tests,",v[2],"lines, used",v[3],"|",k.replace("🧰️framework/","")[-105:],"|",", ".join(sorted(v[4]))[:80])

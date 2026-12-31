"""🔎️ From names-live-lacks.tsv those names that live lacks and g1-m03's old text of the very same file has: importers on live that cannot load because of the loss of 27 December. Also missing files that m03 has. Names the lost change (lost-changes-judged.tsv) that holds the name. Writes lost-names.tsv. Usage: python3 -I lost-names.py"""
import collections,csv,glob,os,re,sqlite3,zlib
L=os.path.expanduser("~/.local/share/semio/");d=sqlite3.connect("file:"+L+"m03-lost.sqlite?mode=ro",uri=True);M={}
for p,z in d.execute("select path,z from rounds join texts using(sha256) where saved=1 order by written_ms"):M[p]=z
get=lambda p:zlib.decompress(M[p]).decode("utf8","replace") if p in M else open(L+"m03-tree-rescue/tree/"+p,encoding="utf8").read() if os.path.isfile(L+"m03-tree-rescue/tree/"+p) else None
J={x[0]:x for x in list(csv.reader(open("lost-changes-judged.tsv",encoding="utf8"),delimiter="\t",quoting=csv.QUOTE_NONE))[1:]};P={os.path.basename(f)[:3]:open(f,encoding="utf8").read() for f in glob.glob(L+"m03-lost-changes/[0-9]*.md")};G=collections.defaultdict(list)
for k,n,i,t in list(csv.reader(open("names-live-lacks.tsv",encoding="utf8"),delimiter="\t",quoting=csv.QUOTE_NONE))[1:]:
    m=get(t)
    if m is None or n and not re.search(r"\bexport\b[^\n]*\b"+re.escape(n)+r"\b",m):continue
    G[t,k].append((n,i))
rows=[]
for (t,k),v in G.items():
    N=sorted({n for n,_ in v});c=[a for a,x in P.items() if t in x and (not N[0] or any(re.search(r"\b"+re.escape(n)+r"\b",x[x.index(t):].split("\n## ")[0]) for n in N))];I=sorted({i for _,i in v});rows.append((sum("🧪️" not in i for i in I),len(I),k,", ".join(N),t,"; ".join(f"{a}({J[a][1]}{J[a][2]})" for a in sorted(c)) or "in no judged change","; ".join(I)))
rows.sort(reverse=True)
with open("lost-names.tsv","w",encoding="utf8") as h:print("importers that are no tests","importers","kind","names","file that lost them","lost change (class, value)","importers",sep="\t",file=h);[print(*x,sep="\t",file=h) for x in rows]
print(len(rows),"files,",sum(x[1] for x in rows),"importers, of these no tests",sum(x[0] for x in rows))
for x in rows:print(x[0],x[1],x[2],x[3][:110],"|","/".join(x[4].split("/")[-5:]),"|",x[5])

"""🧾️ Which patches of the ticket of 21 December were really applied on g1-m03, and which of them does live lack today? Proof is m03's own text (set aside on 27 December, else saved from its tree, else live's text, since m03 had the same): the share of a patch's added lines it holds. Only lines of 13 characters and more, each once per file. Reads the hub only; writes patches-proved.tsv in this folder. Usage: python3 -I patches-proved.py"""
import collections,csv,glob,os,re,sqlite3,zlib
C=os.path.dirname(os.path.abspath(__file__))+"/";R="/Users/ueli/Documents/semio/";L=os.path.expanduser("~/.local/share/semio/");B=glob.glob(R+".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/")[0]
d=sqlite3.connect("file:"+L+"m03-lost.sqlite?mode=ro",uri=True);M={}
for p,z in d.execute("select path,z from rounds join texts using(sha256) where saved=1 order by written_ms desc"):
    if p not in M:M[p]=zlib.decompress(z).decode("utf8","replace")
aside=set(M)
for f in glob.glob(L+"m03-tree-rescue/tree/**/*",recursive=True):
    p=f.split("/m03-tree-rescue/tree/")[1]
    if os.path.isfile(f) and p not in M:M[p]=open(f,encoding="utf8",errors="replace").read()
named={x[5]:x[6] for x in list(csv.reader(open(C+"patches-of-21-december-on-live.tsv",encoding="utf8"),delimiter="\t",quoting=csv.QUOTE_NONE))[1:]};live={};lines=lambda t:{x.strip() for x in t.split("\n")}
def on(p):
    if p not in live:live[p]=lines(open(R+p,encoding="utf8",errors="replace").read()) if os.path.isfile(R+p) else set()
    return live[p]
m3={p:lines(t) for p,t in M.items()};out=[]
for f in sorted(glob.glob(B+"**/*.patch",recursive=True)):
    n=f[len(B):];cur=None;A=collections.defaultdict(set)
    for l in open(f,encoding="utf8",errors="replace"):
        if l.startswith("+++ "):cur=re.sub(r"^b/","",l[4:].rstrip("\n").split("\t")[0])
        elif cur and l.startswith("+") and len(l.strip())>13:A[cur].add(l[1:].strip())
    t=sum(map(len,A.values()))
    if not t:continue
    was=sum(len(a&(m3[p] if p in m3 else on(p))) for p,a in A.items());now=sum(len(a&on(p)) for p,a in A.items());gone={p:len((a&m3[p])-on(p)) for p,a in A.items() if p in m3 and (a&m3[p])-on(p)};q=max(gone,key=gone.get) if gone else ""
    out.append((sum(gone.values()),round(100*was/t),round(100*now/t),t,len(A),n,(named.get(n) or "")[:120],q))
out.sort(key=lambda x:-x[0])
with open(C+"patches-proved.tsv","w",encoding="utf8") as h:
    print("lines m03 had and live lacks","percent on m03","percent on live","added lines","files","patch","log line (match by name)","file with most missing lines",sep="\t",file=h);[print(*x,sep="\t",file=h) for x in out]
P=[x for x in out if x[1]>=80];print("patches",len(out),"| applied on m03 (80 % and more)",len(P),"| of these on live under 20 %",sum(x[2]<20 for x in P),"20-79",sum(20<=x[2]<80 for x in P),"80+",sum(x[2]>=80 for x in P));N=[x for x in out if x[6]];print("named LIVE",len(N),"| proved on m03",sum(x[1]>=80 for x in N),"| of these live under 20 %",sum(x[1]>=80 and x[2]<20 for x in N),"| 20-79 % on m03",sum(20<=x[1]<80 for x in N),"| under 20 % on m03",sum(x[1]<20 for x in N))
U=collections.defaultdict(set)
for x in out:
    if x[1]>=50:
        for p in [x[7]]:U[p].add(x[5])
for x in [x for x in P if x[2]<50][:75]:print(*x[:5],x[5].split("/",1)[-1],sep="\t")

K=[];seen=set();X=collections.defaultdict(list)
for x in out:
    if x[1]<80 or x[2]>=80:continue
    f=B+x[5];cur=None;miss=set()
    for l in open(f,encoding="utf8",errors="replace"):
        if l.startswith("+++ "):cur=re.sub(r"^b/","",l[4:].rstrip("\n").split("\t")[0])
        elif cur in m3 and l.startswith("+") and len(l.strip())>13 and l[1:].strip() in m3[cur] and l[1:].strip() not in on(cur):miss.add((cur,l[1:].strip()))
    if not miss:continue
    if len(miss-seen)<=.1*len(miss):X[max(K,key=lambda k:len(k[1]&miss))[0][5]].append(x[5]);continue
    seen|=miss;K.append((x,miss))
print("changes left after taking out patches contained in others",len(K),"with",len(seen),"lines")
W=L+"m03-lost-changes/";os.makedirs(W,exist_ok=True)
for i,(x,miss) in enumerate(K,1):
    n=f"{i:03d}-"+re.sub(r"[^A-Za-z0-9.]+","-",x[5].split("/",1)[-1])[:60]
    with open(W+n+".md","w",encoding="utf8") as h:
        print("patch:",B+x[5],"\non m03",x[1],"% | on live",x[2],"% | log:",x[6],"\nalso contained:",X.get(x[5],[]),file=h)
        for p in sorted({p for p,_ in miss}):
            print("\n##",p,"\nlive has the file:",os.path.isfile(R+p),"| whole text of m03:",W+"m03/"+p,file=h);[print("  +",l[:400],file=h) for q,l in sorted(miss) if q==p];o=W+"m03/"+p;os.makedirs(os.path.dirname(o),exist_ok=True);open(o,"w",encoding="utf8").write(M[p])
print(sorted(os.listdir(W))[:4])

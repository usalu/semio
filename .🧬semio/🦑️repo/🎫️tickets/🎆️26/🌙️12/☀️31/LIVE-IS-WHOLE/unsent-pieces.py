"""🧩️ Groups a Mac's unsent texts into pieces: reads worker-readiness' list (written, bytes, sum, kind, secured, path), leaves out tickets and locks, compares each text with live (new, same, different with live written later or earlier, only white space) and gathers by project folder with files, newest and oldest writing. Reads the hub only; contents are compared from the secured copies. Usage, from the checkout root: python3 -I unsent-pieces.py <list.tsv> <g1-mNN> [--deep=<levels below the first distinguishing folder, 2>]"""
import collections,hashlib,os,re,sys,time
L,M=sys.argv[1:3];deep=next((int(a[7:]) for a in sys.argv if a.startswith("--deep=")),2);S=os.path.expanduser("~/.local/share/semio/own-texts-secured/")+M+"/";G=collections.defaultdict(list);out=collections.Counter()
STOP={"🏅️standards","📦️packages","🧪️tests"}
def key(p):
    s=p.split("/")
    if s[0]=="🧰️framework" and len(s)>4 and s[1]=="🛍️products":b=5 if s[2]=="💻️os" else 5
    elif s[0]=="🧰️framework":b=3
    elif s[0]=="✏️s" and len(s)>3 and s[1]=="🔌️plugins":b=3
    else:b=2
    k=s[:b]
    for x in s[b:b+deep]:
        if x in STOP or x==s[-1]:break
        k.append(x)
    return "/".join(k)
for l in open(L,encoding="utf8").read().split("\n")[1:]:
    c=l.split("\t")
    if len(c)<6:continue
    w,n,h,kind,sec,p=c[:6]
    if p.startswith(".🧬semio"):out["tickets and repo records"]+=1;continue
    if p.endswith("Cargo.lock"):out["locks"]+=1;continue
    if os.path.isfile(p):
        t=open(p,"rb").read()
        if hashlib.sha256(t).hexdigest()==h:out["by now equal to live"]+=1;continue
        o=S+h;state="white space" if os.path.isfile(o) and open(o,"rb").read().split()==t.split() else "changed"
    else:state="new"
    if state=="changed" and os.stat(p).st_mtime>time.mktime(time.strptime(w[:19],"%Y-%m-%d %H:%M:%S")):state="live later"
    if state=="white space":out["only white space"]+=1;continue
    G[key(p)].append((w,state,sec,p))
T=collections.Counter(x[1] for v in G.values() for x in v);print(M,dict(T));print(M,sum(map(len,G.values())),"texts in",len(G),"pieces | left out:",dict(out))
for k,v in sorted(G.items(),key=lambda z:-len(z[1])):
    W=sorted(x[0] for x in v);print(f"{len(v):4}  new {sum(x[1]=='new' for x in v):3}  changed after live {sum(x[1]=='changed' for x in v):3}  {W[0][5:16]} .. {W[-1][5:16]}  {'' if all(x[2]=='yes' for x in v) else 'NOT ALL SECURED '}{k}")

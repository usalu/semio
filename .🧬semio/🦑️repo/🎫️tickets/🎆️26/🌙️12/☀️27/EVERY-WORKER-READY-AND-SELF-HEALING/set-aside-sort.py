"""🗂️ Sorts set-aside texts no journal knows, by lines, as the joining of the sync compares. Own lines of a text are those no published version of its path has (texts of the store named by the journals, every version in git, live). C: made by a program (by path), apart. Of every other path on a Mac only the newest text is judged: A, all its own lines stand in that Mac's file of today or on live; D, some stand nowhere. B: older texts of the same path, noted; `older only` counts those with own lines that stand neither today nor in the newest text. What set it aside is the event of the round: its sender. Writes <out>.tsv (every text) and <out>-D.tsv (D, by size of the loss). Usage: set-aside-sort.py <judged.json> <out> [<g1-m20>…]"""
import collections,glob,hashlib,json,os,re,subprocess,sys,time
os.chdir("/Users/ueli/Documents/semio");L=os.path.expanduser("~/.local/share/semio/");B="/Users/Shared/semio-store/v1/";only=set(sys.argv[3:])
X=[x for x in json.load(open(sys.argv[1])) if not x["journal"] and (not only or x["mac"] in only)];P={x["path"] for x in X}
PROGRAM=re.compile(r"(\.lock|-lock\.(json|yaml)|\.lockb|\.snap|\.log|\.pyc|\.min\.js|\.tsbuildinfo)$|(^|/)(🗑️generated|generated|dist|target|node_modules|⚡️cache)/|(^|/)(📋️build-owners\.json|🔒️dependencies\.json|🔣️taxonomy\.json)$|🗂️schema-document-index/|🚧️blockers/.*\.jsonl$|🎫️tickets/.*(\.(log|tsv|csv|jsonl|txt|out|sqlite|png|patch)|🎫️ticket\.json)$")
rd=lambda p:open(p,"rb").read() if os.path.isfile(p) else None;ln=lambda b:{s for s in (l.strip() for l in b.decode("utf8","replace").split("\n")) if s};T=lambda ms:time.strftime("%Y-%m-%d %H:%M:%S",time.localtime(ms/1000))
V=collections.defaultdict(set);EV={}
for f in glob.glob(B+"origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p not in P:continue
        j=l.find('"sha256":"');s=l[j+10:j+74] if j>0 else "delete";V[p].add(s);k=l.find('"hlc":"');EV[(p,l[k+7:k+20])]=(f.split("/")[-3],s)
pub={}
def published(p):
    if p not in pub:
        s=ln(rd(p) or b"")
        for h in V[p]:
            b=rd(B+"blobs/"+h[:2]+"/"+h)
            if b is not None:s|=ln(b)
        pub[p]=s
    return pub[p]
git={}
def ingit(p):
    if p not in git:
        s=set();H=subprocess.run(["git","--no-optional-locks","log","--format=%H","--",p],capture_output=True).stdout.decode().split();seen=set()
        for h in H[:400]:
            b=subprocess.run(["git","--no-optional-locks","show",h+":"+p],capture_output=True).stdout;d=hashlib.sha1(b).digest()
            if d not in seen:seen.add(d);s|=ln(b)
        git[p]=s
    return git[p]
G=collections.defaultdict(list);[G[(x["mac"],x["path"])].append(x) for x in X];C=collections.Counter();rows=[];D=[]
for (m,p),xs in G.items():
    xs.sort(key=lambda x:x["writtenMs"]);prog=bool(PROGRAM.search(p));t=L+"set-aside-now/"+m+"/"+hashlib.sha256(p.encode()).hexdigest();now=rd(t);here=ln(now) if now is not None else set();state="there" if now is not None else (rd(t+".error") or b"not read").decode();new=None
    for x in reversed(xs):
        b=rd(L+"set-aside-secured/"+m+"/"+x["sha256"]);miss=None;sender,sha=EV.get((p,x["round"].split("-")[0]),(x["origin"],""))
        if b is None:g="above 1 MiB" if x["bytes"]>2**20 else "not secured"
        else:
            own=ln(b)-published(p);miss=own-here
            if miss and not prog:miss-=ingit(p)
            if prog:g="C"
            elif new is None:g="A" if not miss else "D";new=ln(b)
            else:g="B" if not (miss-new) else "B older only";miss=miss-new if g!="B" else miss
        C[(m,g)]+=1;r=[g,m,T(x["writtenMs"]),x["sha256"],x["bytes"],"yes" if b is not None else "no","" if miss is None else len(miss),state,sender,sha[:12],p];rows.append(r)
        if g=="D":D.append((r,sorted(miss)))
open(sys.argv[2]+".tsv","w",encoding="utf8").write("group\tmac\tset aside\tsum\tbytes\tsecured\tlines nowhere\tfile there today\tset aside by an event of\tits text\tpath\n"+"".join("\t".join(map(str,r))+"\n" for r in rows))
D.sort(key=lambda d:(d[0][1],-d[0][6]));open(sys.argv[2]+"-D.tsv","w",encoding="utf8").write("mac\tlines nowhere\tset aside\tsum\tfile there today\tset aside by an event of\tits text\tpath\tfirst lines\n"+"".join("\t".join(map(str,[r[1],r[6],r[2],r[3],r[7],r[8],r[9],r[10]," ⏎ ".join(s[:80] for s in q[:4]).replace("\t"," ")]))+"\n" for r,q in D))
for m in sorted({k[0] for k in C}):print(m,{g:C[(m,g)] for g in("A","B","B older only","C","D","above 1 MiB","not secured") if C[(m,g)]},"D by state",dict(collections.Counter(r[7] for r,_ in D if r[1]==m)),"by sender",dict(collections.Counter(r[8] for r,_ in D if r[1]==m).most_common(4)),flush=True)

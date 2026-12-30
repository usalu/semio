"""🕰️ When did the lines a patch adds leave each of its files? Every published text of the file since <days> with how many of the added lines it holds, by the journals and the store. Usage: python3 -I when-lines-left.py <patch> [days=12]"""
import collections,glob,json,os,re,sys,time
B="/Users/Shared/semio-store/v1/blobs/";F={};cur=None
for l in open(sys.argv[1],encoding="utf8"):
    if l.startswith("+++ b/"):cur=l[6:].rstrip("\n").split("\t")[0];F[cur]=[]
    elif cur and l.startswith("+") and not l.startswith("+++") and len(l.strip())>12:F[cur].append(l[1:].strip())
lo=(time.time()-86400*float(sys.argv[2] if len(sys.argv)>2 else 12))*1000;H=collections.defaultdict(list)
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f or os.path.getmtime(f)*1000<lo:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"')
        if l[i+8:l.find('"',i+8)] in F:
            e=json.loads(l)
            if int(e["hlc"][:13])>lo:H[e["path"]].append((e["hlc"],f.split("/")[-3],e["operation"],e.get("sha256"),e.get("base")))
for p,A in F.items():
    print("\n",p[-90:],"added lines",len(A),flush=True);had=None
    for h,m,o,s,b in sorted(H[p]):
        q=B+(s or "")[:2]+"/"+(s or "");n="deleted" if o=="delete" else "text gone" if not os.path.isfile(q) else sum(a in open(q,encoding="utf8",errors="replace").read() for a in A);mark="  <== LEFT" if isinstance(had,int) and isinstance(n,int) and n<had*.6 else ""
        print("  ",time.strftime("%d %b %H:%M:%S",time.localtime(int(h[:13])/1000)),m.ljust(10),(s or "-")[:8],"base",(b or "-")[:8],"holds",n,mark)
        if isinstance(n,int):had=n

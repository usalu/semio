"""🕰️ Replays the stale-writer rule of the hub over the fleet journals for a window: every put of another machine than the hub onto a path whose head (latest put or delete before it, by hlc, all origins) has other content, sorted by what its base is and whether the put lacks lines of the head, and whether the hub's ledger of held puts has it. The history of a path comes from every segment in the store, so it approximates the hub's ring of contents. Reads only.
Usage, from the checkout root: python3 -I hold-replay.py "<YYYY-MM-DD HH:MM>" "<YYYY-MM-DD HH:MM>" [grace seconds=60]"""
import bisect,collections,glob,json,os,sys,time
S="/Users/Shared/semio-store/v1/";at=lambda t:int(time.mktime(time.strptime(t,"%Y-%m-%d %H:%M"))*1000);A,B=at(sys.argv[1]),at(sys.argv[2]);G=float(sys.argv[3]) if len(sys.argv)>3 else 60
files=[f for f in glob.glob(S+"origins/*/segments/*.jsonl") if "/._" not in f]
def rows(wanted=None,since=0):
    for f in files:
        if os.path.getmtime(f)*1000<since:continue
        o=f.split("/")[-3]
        for l in open(f,encoding="utf8",errors="replace"):
            i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
            if wanted is None:
                j=l.find('"hlc":"');h=l[j+7:j+20]
                if not (h.isdigit() and A<=int(h)<B):continue
            elif p not in wanted:continue
            try:e=json.loads(l)
            except ValueError:continue
            yield o,e
window=[(o,e) for o,e in rows(since=A) if o!="g1-server" and e["operation"]=="put" and not e["path"].startswith((".git/",".cache/f/"))];P={e["path"] for _,e in window};H=collections.defaultdict(list)
for o,e in rows(P):H[e["path"]].append((e["hlc"],o,e["operation"],e.get("sha256")))
for p in H:H[p].sort()
held=set()
for l in open(".cache/f/held-stale.jsonl",encoding="utf8",errors="replace"):
    i=l.find('"hlc":"')
    j=l.find('"wallMs":')
    if j>=0 and int(l[j+9:j+22])>=A-60000:
        e=json.loads(l);held.add((e["path"],e["hlc"]))
def blob(s):
    try:return open(f"{S}blobs/{s[:2]}/{s}","rb").read()
    except (OSError,TypeError):return None
lines=lambda b:collections.Counter(x.strip() for x in b.split(b"\n") if x.strip())
C=collections.Counter();N=collections.Counter();M=collections.defaultdict(collections.Counter);ex=[]
for o,e in window:
    h=H[e["path"]];n=bisect.bisect_left(h,(e["hlc"],));before=h[:n]
    if not before:C["no earlier event of the path"]+=1;continue
    head=before[-1];sha,base=e.get("sha256"),e.get("base")
    if head[2]!="put":C["head is not a put (delete or link)"]+=1;continue
    if sha==head[3]:C["same content as the head"]+=1;continue
    ring=list(dict.fromkeys(x[3] for x in before if x[2]=="put"));limit=ring.index(head[3]);older=set(ring[:limit])
    age=(int(e["hlc"][:13])-int(head[0][:13]))/1000
    kind="base is the head" if base==head[3] else "no base" if base is None else ("base older than the head, head >= grace" if age>=G else "base older than the head, head younger than grace") if base in older else "base never a content of the path"
    if kind!="base is the head" and sha in older and (base is None or base!=head[3] and base in older):kind+=" + content is an older one (ring rule)"
    if kind=="base is the head":C[kind]+=1;continue
    a,b=blob(sha),blob(head[3]);lost="unreadable" if a is None or b is None else "lacks lines of the head" if lines(b)-lines(a) else "has every line of the head"
    if head[1]==o:kind+=" (own head)"
    w="held" if (e["path"],e["hlc"]) in held else "accepted";C[kind+" | "+lost+" | "+w]+=1
    if w=="accepted" and kind.startswith("no base") and lost.startswith("lacks"):N[o+" over "+head[1]]+=1
    if w=="accepted" and kind.startswith("base older") and "grace" in kind and ">=" in kind:M[o][lost]+=1;ex.append((time.strftime("%T",time.localtime(int(e["hlc"][:13])/1000)),o,head[1],int(age),lost,e["path"][-90:]))
print(sys.argv[1],"to",sys.argv[2],"| grace",G,"s | puts of others than the hub:",len(window),"| held rows of the hub since the start:",len(held))
for k,n in sorted(C.items(),key=lambda x:-x[1]):print(f"{n:6} {k}")
print("accepted though base older than the head and head past grace:",dict((k,dict(v)) for k,v in M.items()))
print("accepted without a base and lacking lines of the head, sender over writer of the head:",dict(N))
for x in ex[:12]:print("  ",*x)

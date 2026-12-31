"""🔔️ Rings when a machine sends a file WITHOUT naming a base over a newer text of ANOTHER machine, which nobody notices today. Reads the journals and the store only.
A line counts as lost when it stands in the overwritten text, not in the sent one, and not in the likely base either (the earlier version of the path nearest to the sent text, from the last 12); a line the sender's own base had may have been removed on purpose. Puts that repeat the head or an earlier text of the path word for word are named `back to an earlier text`.
Usage, from the checkout root: python3 -I overwrite-bell.py --days=7 [--rows=<tsv>]  counts back once | python3 -u -I overwrite-bell.py --watch=<hours>  looks every 20 s, one line per case, g1-m18, m03 and m15 marked (behind live on 31 December); overwritten and sent texts are secured in ~/.local/share/semio/overwritten-texts either way."""
import collections,glob,hashlib,json,os,sys,time
S="/Users/Shared/semio-store/v1/";D=os.path.expanduser("~/.local/share/semio/overwritten-texts/");os.makedirs(D,mode=0o700,exist_ok=True);arg=lambda k,d=None:next((a.split("=",1)[1] for a in sys.argv if a.startswith(f"--{k}=")),d)
days=float(arg("days",7));H=collections.defaultdict(list);at={};done=set();L=lambda b:collections.Counter(x.strip() for x in b.split(b"\n") if x.strip())
def blob(s,keep=False):
    if not s or s[0] not in "0123456789abcdef":return None
    for q in(f"{S}blobs/{s[:2]}/{s}",D+s):
        if os.path.isfile(q):
            b=open(q,"rb").read()
            if keep and not os.path.isfile(D+s) and hashlib.sha256(b).hexdigest()==s:open(D+s+".tmp","wb").write(b);os.replace(D+s+".tmp",D+s)
            return b
def read(since):
    new=[]
    for f in glob.glob(S+"origins/*/segments/*.jsonl"):
        if "/._" in f:continue
        try:i=os.stat(f)
        except OSError:continue
        if f not in at and i.st_mtime<since-(10 if arg("watch") else 30)*86400:continue
        k=at.get(f,0)
        if k and i.st_size<k:k=0
        if i.st_size==k:continue
        o=f.split("/")[-3]
        with open(f,"rb") as r:
            r.seek(k)
            for l in r:
                if not l.endswith(b"\n"):break
                k+=len(l)
                try:e=json.loads(l)
                except ValueError:continue
                p=e.get("path","")
                if not p or p.startswith(".git/") or "🗑️generated" in p:continue
                row=(e["hlc"],o,e.get("sha256") if e.get("operation")=="put" else None,e.get("base"),p);new.append(row);H[p].append(row[:4])
        at[f]=k
    return new
def judge(r):
    h,o,s,b,p=r
    if b or not s:return None
    B=sorted(x for x in H[p] if x[0]<h)
    if not B or B[-1][1]==o or B[-1][2] in(None,s):return None
    head=B[-1];a=blob(head[2]);n=blob(s)
    if a is None or n is None or len(a)>2e6 or len(n)>2e6 or b"\0" in a[:4000]:return None
    old=any(x[2]==s for x in B);c=[(sum((L(t)-L(n)).values())+sum((L(n)-L(t)).values()),t) for t in(blob(x[2]) for x in B[:-1][-12:]) if t is not None];base=min(c,key=lambda x:x[0])[1] if c else b"";lost=sum((L(a)-L(n)-L(base)).values())
    return dict(t=int(h[:13])/1000,sender=o,over=head[1],lost=lost,old=old,head=head[2],sent=s,path=p)
def keep(x):
    if x["lost"]:blob(x["head"],True);blob(x["sent"],True)
if arg("watch"):
    end=time.time()+3600*float(arg("watch"));start=time.time();read(start);print(time.strftime("%T"),"watching, journals read",flush=True);wait=[]
    while time.time()<end:
        time.sleep(20);wait+=[(time.time(),r) for r in read(start)];ripe=[r for t,r in wait if time.time()-t>=20];wait=[(t,r) for t,r in wait if time.time()-t<20]
        for r in ripe:
            x=judge(r)
            if x and x["lost"]:
                keep(x);live=x["path"];now=0
                if os.path.isfile(live):now=sum((L(blob(x["head"]))-L(open(live,"rb").read())).values())
                late="LATE MACHINE " if x["sender"] in("g1-m18","g1-m03","g1-m15") else "";print(time.strftime("%T"),late+f"OVERWRITTEN {x['lost']} lines of {x['over']} by {x['sender']}{' (back to an earlier text)' if x['old'] else ''} | head {x['head'][:8]} sent {x['sent'][:8]} | {x['path']}",flush=True)
else:
    cut=time.time()-days*86400;A=[r for r in read(cut) if int(r[0][:13])/1000>cut and r[2] and not r[3]];R=[x for x in map(judge,A) if x];X=[x for x in R if x["lost"]];[keep(x) for x in X]
    print(time.strftime("%d %T"),len(A),"puts without a base in",days,"days,",len(R),"over another machine's newer text,",len(X),"with lost lines, sum",sum(x["lost"] for x in X))
    c=collections.defaultdict(lambda:[0,0,0]);d=collections.Counter()
    for x in X:c[x["sender"]][0]+=1;c[x["sender"]][1]+=x["lost"];c[x["sender"]][2]+=x["old"];d[time.strftime("%d",time.localtime(x["t"])),x["sender"]]+=1
    for m,(n,l,o) in sorted(c.items(),key=lambda k:-k[1][0]):print(f"{m:10} {n:5} files {l:7} lines, {o} back to an earlier text | by day",{k[0]:v for k,v in sorted(d.items()) if k[1]==m})
    if arg("rows"):open(arg("rows"),"w",encoding="utf8").write("".join("\t".join([time.strftime("%d %T",time.localtime(x["t"])),x["sender"],x["over"],str(x["lost"]),str(x["old"]),x["head"],x["sent"],x["path"]])+"\n" for x in sorted(X,key=lambda x:x["t"])))

"""🛟️ Secures refused texts so that no clean-up of the store takes them, and says how much of each lives on. Reads the rows of refused-count.py (`--rows`), copies the refused text and, where known, its base from the store to ~/.local/share/semio/refused-texts/<sha256>, checks each copy by its sum, and writes index.tsv there (sum, bytes, machine, winner, time, base, case, class, added lines, lines missing on live, path). Class: `contained` when every line the author added against the base (by count, without blanks at the ends, blank lines left out) is in live's text, `partly`, or `not`; without a base every line counts and the class ends in `?`, since a missing line may be one the other side removed on purpose. Writes nothing into the checkout or the store.
Usage, from the checkout root: python3 -I refused-secure.py <rows.tsv>"""
import collections,glob,hashlib,json,os,sys,time
S="/Users/Shared/semio-store/v1/";D=os.path.expanduser("~/.local/share/semio/refused-texts/");os.makedirs(D,mode=0o700,exist_ok=True);h=lambda b:hashlib.sha256(b).hexdigest()
R=[l.rstrip("\n").split("\t") for l in open(sys.argv[1],encoding="utf8")];R=[r for r in R if r[3] in("only in the store","it was sent, live is NOT built on it","refused text not in the store")];P={r[7] for r in R};base={}
def note(p,s,b):
    if b and b!=s:base.setdefault((p,s),b)
if os.path.isfile(".cache/f/held-stale.jsonl"):
    for l in open(".cache/f/held-stale.jsonl",encoding="utf8",errors="replace"):
        try:j=json.loads(l)
        except ValueError:continue
        if j.get("path") in P:note(j["path"],j.get("sha256"),j.get("base"))
for f in glob.glob(S+"origins/*/segments/*.jsonl"):
    if "/._" in f or os.path.getmtime(f)<time.time()-4*86400:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"')
        if l[i+8:l.find('"',i+8)] in P:
            try:e=json.loads(l)
            except ValueError:continue
            note(e["path"],e.get("sha256"),e.get("base"))
def blob(s):
    if not s:return None
    if os.path.isfile(D+s):return open(D+s,"rb").read()
    q=f"{S}blobs/{s[:2]}/{s}"
    if not os.path.isfile(q):return None
    b=open(q,"rb").read()
    if h(b)!=s:return None
    t=D+s+f".{os.getpid()}.tmp";open(t,"wb").write(b);os.replace(t,D+s);return b
lines=lambda b:collections.Counter(x.strip() for x in b.decode("utf8","replace").split("\n") if x.strip());C=collections.Counter();out=[]
for t,o,w,case,kind,s,ws,p in R:
    b=blob(s);B=base.get((p,s));bb=blob(B);live=open(p,"rb").read() if os.path.isfile(p) else b""
    if b is None:c,a,m="NOT SECURED",0,0
    elif b"\0" in b[:4096]:c,a,m="binary",0,0
    else:
        add=lines(b)-(lines(bb) if bb is not None else collections.Counter());miss=add-lines(live);a,m=sum(add.values()),sum(miss.values());c=("contained" if not m else "not" if m==a else "partly")+("" if bb is not None or not m else "?")
    C[case,c]+=1;out.append([s,str(len(b) if b else 0),o,w,t,B or "-",case,c,str(a),str(m),p])
open(D+"index.tsv","w",encoding="utf8").write("\n".join("\t".join(x) for x in sorted(out,key=lambda x:(x[6],x[7],-int(x[9]))))+"\n")
print(time.strftime("%d %T"),len(R),"files, secured",sum(os.path.isfile(D+r[5]) for r in R),"of them,",sum(os.path.getsize(D+f) for f in os.listdir(D))//1024,"KB in",D);[print(f"{n:5} {k[0]} | {k[1]}") for k,n in sorted(C.items())]

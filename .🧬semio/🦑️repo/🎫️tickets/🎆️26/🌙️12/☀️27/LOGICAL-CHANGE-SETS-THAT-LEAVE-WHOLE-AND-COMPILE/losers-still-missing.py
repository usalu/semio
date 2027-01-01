"""🥀️ From the lists of conflicts all Macs publish: which losing texts held lines that are missing on live today? One row a losing text, most missing first. Reads the store and single files of live.
losers-still-missing.py <conflicts-published.jsonl> > <tsv>. Missing: lines the losing text had added over its base (or, without a base, over the winning text) that stand nowhere in live's file today, lines of fewer than four letters left out. Not judged: whether they live on in other words or elsewhere."""
import collections,json,os,re,sys,time
V="/Users/Shared/semio-store/v1/blobs/";W="/Users/ueli/Documents/semio/";C=collections.Counter;M={}
def key(b):return None if b is None or b"\0" in b[:4000] else C(l.strip() for l in b.decode("utf8","replace").split("\n") if len(l.strip())>3)
def blob(s):
    if not s:return None
    if s not in M:
        try:M[s]=key(open(f"{V}{s[:2]}/{s}","rb").read()) if os.path.getsize(f"{V}{s[:2]}/{s}")<1<<20 else None
        except OSError:M[s]=None
    return M[s]
G={};n=C()
for l in open(sys.argv[1],encoding="utf8"):
    r=json.loads(l);p=r["path"]
    if "🎫️tickets" in p or re.search(r"(^|/)(Cargo\.lock|bun\.lock|package\.json)$|\.generated\.|schema-document-index|/🗑️",p) or r.get("winnerOrigin")==r["loserOrigin"]:n["left out: tickets, locks, generated, own"]+=1;continue
    g=G.setdefault((p,r["loserSha256"]),dict(r,macs=set()));g["macs"].add(r["mac"]);g["baseSha256"]=g.get("baseSha256") or r.get("baseSha256");g["atMs"]=min(g["atMs"],r["atMs"]);g["reason"]=g.get("reason") or r.get("reason")
live={};out=[]
for (p,s),r in G.items():
    if p not in live:
        try:live[p]=key(open(W+p,"rb").read())
        except OSError:live[p]=None
    L=blob(s);B=blob(r.get("baseSha256")) or blob(r.get("winnerSha256"))
    if L is None or B is None:n["no text to compare"]+=1;continue
    if live[p] is None:n["file not on live"]+=1;continue
    add=L-B;miss=sum((add-live[p]).values());a=sum(add.values())
    if miss==0:n["nothing missing"]+=1;continue
    out.append((miss,a,time.strftime("%d.%m. %H:%M",time.localtime(r["atMs"]/1000)),r["loserOrigin"],r.get("winnerOrigin"),r.get("reason") or "-","base known" if r.get("baseSha256") else "against the winner",len(r["macs"]),p,s,r.get("winnerSha256")))
print("lines missing\tlines added\twhen\twhose text lost\twho won\treason\tcompared with\tseen by Macs\tfile\tlosing text\twinning text");[print(*o,sep="\t") for o in sorted(out,reverse=True)]
print(len(G),"losing texts;",dict(n),"| with lines missing",len(out),"| 10 lines and more",sum(o[0]>=10 for o in out),"| of the last 3 days",sum(o[2][3:5]=="01" or o[2][:2] in("30","31") for o in out),file=sys.stderr)

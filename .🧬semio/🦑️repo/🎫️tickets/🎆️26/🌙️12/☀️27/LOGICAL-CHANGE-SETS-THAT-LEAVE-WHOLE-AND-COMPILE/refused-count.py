"""🧮️ How many edits the fleet refused in the last hours because another machine had changed the same file (`conflicts.json` of every machine), and what became of them: it was sent and live's text is built on it by the chain of named bases, it was sent and live's is not, live holds the refused text, or it lies only in the store. Reads the store and live only; asks no machine. A machine's list may be cut to its newest entries: `list from` says how far back it reaches.
Usage, from the checkout root: python3 -I refused-count.py [hours=24] [--rows=<file.tsv>]"""
import collections,glob,hashlib,json,os,sys,time
H=float(next((a for a in sys.argv[1:] if not a.startswith("--")),24));OUT=next((a[7:] for a in sys.argv if a.startswith("--rows=")),None);S="/Users/Shared/semio-store/v1/";now=time.time()*1000;cut=now-H*3600e3
R=[];info={}
for f in sorted(glob.glob(S+"origins/*/conflicts.json")):
    m=f.split("/")[-2];d=json.load(open(f));L=d["conflicts"];info[m]=(len(L),min((x["atMs"] for x in L),default=0),os.path.getmtime(f));R+=[dict(x,at=m) for x in L if x["atMs"]>cut]
P={x["path"] for x in R};puts=collections.defaultdict(list)
for f in glob.glob(S+"origins/*/segments/*.jsonl"):
    if "/._" in f or os.path.getmtime(f)*1000<cut:continue
    o=f.split("/")[-3]
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in P:
            try:e=json.loads(l)
            except ValueError:continue
            puts[p].append((e["hlc"],o,e.get("sha256"),e.get("base")))
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None;live={p:sha(p) for p in P};last={}
for x in R:
    k=(x["path"],x["loserOrigin"])
    if k not in last or last[k]["atMs"]<x["atMs"]:last[k]=x
kind=lambda p:"ticket" if "🎫️tickets/" in p else "generated" if "🤖️generated" in p or "🗑️generated" in p else "code or data"
C=collections.Counter();M=collections.defaultdict(collections.Counter);rows=[]
for(p,o),x in last.items():
    s=x["loserSha256"]
    if s and live[p]==s:w="live holds it"
    elif s and any(q==s for _,_,q,_ in puts[p]):
        went=min(h for h,_,q,_ in puts[p] if q==s);after=sorted(r for r in puts[p] if r[0]>went);built={s}
        for _,_,q,b in after:
            if b in built:built.add(q)
        w="it was sent, live is built on it" if live[p] in built else "it was sent, live is NOT built on it"
    elif any(int(h[:13])>x["atMs"] and a==o for h,a,_,_ in puts[p]):w="author sent a later text"
    elif live[p]==None:w="file is gone from live"
    else:w="only in the store" if s and os.path.isfile(f"{S}blobs/{s[:2]}/{s}") else "refused text not in the store"
    C[w,kind(p)]+=1;M[o][w]+=1;rows.append((time.strftime("%d %T",time.localtime(x["atMs"]/1000)),o,x["winnerOrigin"],w,kind(p),str(s),str(x["winnerSha256"]),p))
print(time.strftime("%d %T"),f"last {H:g} h: {len(R)} refusals, {len(last)} different files by author")
for (w,k),n in sorted(C.items(),key=lambda x:-x[1]):print(f"{n:6} {w} | {k}")
for o,c in sorted(M.items()):print(o,dict(c))
print("list from:",{m:(n,time.strftime("%d. %H:%M",time.localtime(a/1000)) if a else "-","stale" if time.time()-t>7200 else "") for m,(n,a,t) in info.items()})
if OUT:open(OUT,"w",encoding="utf8").write("\n".join("\t".join(r) for r in sorted(rows))+"\n")

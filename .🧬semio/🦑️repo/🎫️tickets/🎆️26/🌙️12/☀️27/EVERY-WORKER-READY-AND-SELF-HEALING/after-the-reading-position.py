"""What a worker still has to read: the journal entries of the others behind its published reading position, by kind of file and by sender. Usage: after-the-reading-position.py <machine>… Reads the store only."""
import collections,glob,json,os,re,sys,time
S="/Users/Shared/semio-store/v1/origins/"
def kind(p):
    if p.startswith(".git/"): return "git objects"
    if "🎫️tickets/" in p: return "tickets"
    if "🤖️generated" in p or "🗑️generated" in p or "/dist/" in p: return "generated"
    if p.endswith("Cargo.lock") or p.endswith("bun.lock"): return "locks"
    if "🚧️blockers" in p: return "blockers"
    if "🧪" in p: return "tests"
    return "sources" if re.search(r"\.(rs|ts|tsx|mjs|js|py|sh|css|html|wit|proto|graphql|toml|json)$",p) else "other"
for m in sys.argv[1:]:
    a=json.load(open(S+m+"/attest.json"));C=a["cursors"];K=collections.Counter();B=collections.Counter();O=collections.Counter();P=set();n=0;old=9e15
    for o,c in C.items():
        if o==m: continue
        for f in glob.glob(S+o+"/segments/*.jsonl"):
            if "/._" in f: continue
            g=int(re.findall(r"\d+",os.path.basename(f))[-1])
            if g<c["segment"]: continue
            with open(f,"rb") as h:
                if g==c["segment"]: h.seek(c["bytes"])
                for l in h:
                    try: j=json.loads(l)
                    except Exception: continue
                    p=j.get("path","");k=kind(p);n+=1;K[k]+=1;b=j.get("bytes") or j.get("size") or 0
                    B[k]+=b;O[o]+=1;P.add(p);old=min(old,int(j["hlc"].split("-")[0]))
    q=a.get("queue") or {};print(m,"read position published",time.strftime("%H:%M:%S",time.localtime(os.path.getmtime(S+m+"/attest.json"))),"| behind it",n,"entries,",len(P),"files; oldest",time.strftime("%d. %H:%M",time.localtime(old/1000)) if n else "-","| taken in but not applied",q.get("incoming"),"(files",q.get("checkout"),")");print("   kinds",{k:(v,round(B[k]/1e6,1)) for k,v in K.most_common()},"senders",dict(O.most_common(6)))

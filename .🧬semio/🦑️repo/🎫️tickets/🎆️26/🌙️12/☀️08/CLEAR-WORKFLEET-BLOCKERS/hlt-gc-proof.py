import glob, json, mmap, os, struct, sys, zlib, random, bisect, datetime, collections
STORE="/Users/Shared/semio-store/v1"
PACKS={"7f7b76c2":"f3aed626ed8a","c813ea23":"3c33a133bdbb","06e6d8cd":"8ba55ee46f10","7ae67d5e":"c80e9e1a2739"}
def blobpath(prefix):
    for p in glob.glob(f"{STORE}/blobs/{prefix[:2]}/{prefix}*"): return p
class Idx:
    def __init__(self,path):
        self.f=open(path,"rb"); self.m=mmap.mmap(self.f.fileno(),0,access=mmap.ACCESS_READ)
        assert self.m[:8]==b"\xfftOc\x00\x00\x00\x02"
        self.fan=struct.unpack(">256I",self.m[8:8+1024]); self.n=self.fan[255]; self.base=8+1024
    def has(self,oid):
        b=oid[0]; lo=self.fan[b-1] if b else 0; hi=self.fan[b]
        while lo<hi:
            mid=(lo+hi)//2; off=self.base+mid*20; cur=self.m[off:off+20]
            if cur==oid: return True
            if cur<oid: lo=mid+1
            else: hi=mid
        return False
idx={}
for name,pre in PACKS.items():
    p=blobpath(pre)
    if p: idx[name]=Idx(p)
first={}
for seg in glob.glob(f"{STORE}/origins/g1-server/segments/*.jsonl"):
    with open(seg,encoding="utf8") as f:
        for l in f:
            if '/pack/pack-' in l and '.idx"' in l and '"put"' in l:
                r=json.loads(l); k=r["path"].split("pack-")[1][:8]
                if k in PACKS: first[k]=min(first.get(k,1<<62),int(r["hlc"].split("-")[0]))
print("packs",{k:(idx[k].n if k in idx else None, datetime.datetime.fromtimestamp(first[k]/1000).isoformat()) for k in first})
def loose(origin):
    out=[]
    for seg in sorted(glob.glob(f"{STORE}/origins/{origin}/segments/*.jsonl")):
        with open(seg,encoding="utf8") as f:
            for l in f:
                if '"path":".git/objects/' not in l or '"put"' not in l: continue
                r=json.loads(l); p=r["path"].split("/")
                if len(p)==4 and p[2]!="pack" and len(p[2])==2 and len(p[3])==38:
                    out.append((int(r["hlc"].split("-")[0]),p[2]+p[3],r.get("sha256")))
    return out
def kind(sha):
    p=blobpath(sha[:16]) if sha else None
    if not p: return "?"
    try: return zlib.decompress(open(p,"rb").read()).split(b" ",1)[0].decode()
    except Exception: return "?"
res={}
for origin in sys.argv[1:]:
    rows=loose(origin); n=len(rows)
    inpack=collections.Counter(); after=collections.Counter(); anyp=0; anya=0
    for ms,oid,sha in rows:
        b=bytes.fromhex(oid); hit=[k for k,i in idx.items() if i.has(b)]
        if hit: anyp+=1
        if any(ms>first.get(k,1<<62)+3600_000 for k in hit): anya+=1
        for k in hit: inpack[k]+=1
    rows.sort(); runs=[]; cur=[rows[0]] if rows else []
    for r in rows[1:]:
        if r[0]-cur[-1][0]<=30_000: cur.append(r)
        else: runs.append(cur); cur=[r]
    if cur: runs.append(cur)
    sizes=sorted((len(r) for r in runs),reverse=True)
    perday=collections.Counter(datetime.datetime.fromtimestamp(ms/1000).strftime("%m-%d") for ms,_,_ in rows)
    last=[r for r in rows if r[0]>rows[-1][0]-48*3600_000]
    lh=collections.Counter(datetime.datetime.fromtimestamp(ms/1000).strftime("%d %H") for ms,_,_ in last)
    top=sorted(((len(r),datetime.datetime.fromtimestamp(r[0][0]/1000).strftime("%m-%d %H:%M"),round((r[-1][0]-r[0][0])/1000)) for r in runs),reverse=True)[:6]
    sample=random.Random(1).sample(rows,min(300,n)); ks=collections.Counter(kind(s) for _,_,s in sample)
    res[origin]=dict(puts=n,distinct=len({o for _,o,_ in rows}),in_any_old_pack=anyp,pack_hit_after_pack_existed_1h=anya,per_pack=dict(inpack),runs_gap30s=len(runs),top_runs_size_start_seconds=top,share_top5_runs=round(sum(sizes[:5])/max(n,1),3),perday=dict(sorted(perday.items())[-8:]),last48h_per_hour=dict(sorted(lh.items())),types_sample300=dict(ks))
    print(origin,json.dumps(res[origin],ensure_ascii=False),flush=True)

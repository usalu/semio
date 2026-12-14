import glob, json, mmap, struct, collections, sys
STORE="/Users/Shared/semio-store/v1"
PACKS={"7f7b76c2":"f3aed626ed8a","c813ea23":"3c33a133bdbb","06e6d8cd":"8ba55ee46f10","7ae67d5e":"c80e9e1a2739"}
def blobpath(prefix):
    for p in glob.glob(f"{STORE}/blobs/{prefix[:2]}/{prefix}*"): return p
class Idx:
    def __init__(self,path):
        self.f=open(path,"rb"); self.m=mmap.mmap(self.f.fileno(),0,access=mmap.ACCESS_READ)
        self.fan=struct.unpack(">256I",self.m[8:1032]); self.n=self.fan[255]
    def has(self,oid):
        b=oid[0]; lo=self.fan[b-1] if b else 0; hi=self.fan[b]
        while lo<hi:
            mid=(lo+hi)//2; off=1032+mid*20; cur=self.m[off:off+20]
            if cur==oid: return True
            lo,hi=(mid+1,hi) if cur<oid else (lo,mid)
        return False
idx={k:Idx(blobpath(v)) for k,v in PACKS.items()}
WIN=1797127000000
for origin in ("g1-m08","g1-m12"):
    c=collections.Counter(); n=0
    for seg in sorted(glob.glob(f"{STORE}/origins/{origin}/segments/*.jsonl"))[-6:]:
        for l in open(seg,encoding="utf8"):
            if '"path":".git/objects/' not in l or '"put"' not in l: continue
            r=json.loads(l); p=r["path"].split("/")
            if int(r["hlc"].split("-")[0])<WIN or len(p)!=4 or p[2]=="pack" or len(p[2])!=2: continue
            n+=1; b=bytes.fromhex(p[2]+p[3]); hit=tuple(sorted(k for k,i in idx.items() if i.has(b))); c[hit]+=1
    print(origin,n,"in no pack:",c[()],"in 7f7b or c813 (old 8GiB):",sum(v for k,v in c.items() if "7f7b76c2" in k or "c813ea23" in k),dict((",".join(k) or "none",v) for k,v in c.items()))

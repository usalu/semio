"""🔒️ What a stage changes in every Cargo.lock it holds: packages added and removed, versions changed, edges added and removed, each split into this repository's crates and outside packages.
Usage: python3 -I lock-diff.py <stage> [--long]. Exit 0: only our own crates and their edges were added, 1: anything else."""
import hashlib,json,os,re,sys
R="/Users/ueli/Documents/semio/";S=os.path.expanduser("~/.local/share/semio/")+sys.argv[1]+"/";long="--long" in sys.argv;worst=0
def load(text):
    out={}
    for b in text.split("[[package]]\n")[1:]:
        g=lambda k:(re.search(rf'(?m)^{k} = "([^"]*)"',b) or [0,None])[1];d=re.search(r"(?ms)^dependencies = \[\n(.*?)^\]",b)
        out[g("name"),g("version"),g("source")]=(g("checksum"),frozenset(re.findall(r'"([^"]+)"',d[1])) if d else frozenset())
    return out
rows=[]
for p,base in sorted(json.load(open(S+"stage.json",encoding="utf8"))["bases"].items()):
    if not p.endswith("Cargo.lock"):print("other file",p,"same as live" if open(S+"tree/"+p,"rb").read()==open(R+p,"rb").read() else "");continue
    raw=open(R+p,"rb").read();old,new=load(raw.decode()),load(open(S+"tree/"+p,encoding="utf8").read());add=set(new)-set(old);gone=set(old)-set(new);ours=lambda k:k[2] is None
    versions=sorted({n for n,_,s in add if s}&{n for n,_,s in gone if s});edges=[(k,sorted(new[k][1]-old[k][1]),sorted(old[k][1]-new[k][1])) for k in set(new)&set(old) if new[k][1]!=old[k][1]];sums=[k for k in set(new)&set(old) if new[k][0]!=old[k][0]]
    outside=[k for k in add if not ours(k) and k[0] not in versions];out_gone=[k for k in gone if not ours(k) and k[0] not in versions]
    clean=not(gone or versions or outside or sums or any(e[2] for e in edges));worst|=not clean
    print(f"{p[:-11] or '.'} | base {'ok' if hashlib.sha256(raw).hexdigest()==base else 'MOVED'} | ours +{sum(map(ours,add))} -{sum(map(ours,gone))} | outside +{len(outside)} -{len(out_gone)} | versions changed {len(versions)} | crates with edges +{sum(bool(e[1]) for e in edges)} -{sum(bool(e[2]) for e in edges)} | checksums changed {len(sums)} | {'clean' if clean else 'LOOK'}")
    if long or not clean:
        for k in sorted(add,key=str):print("   +",k[0],k[1],"" if ours(k) else "outside")
        for k in sorted(gone,key=str):print("   -",k[0],k[1],"" if ours(k) else "outside")
        for k,a,g in sorted(edges,key=str)[:40]:print("   edges",k[0],"+",a,"-",g)
sys.exit(worst)

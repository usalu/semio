"""🚶️ How many entries stand before some files in the queue of a machine: today's sync applies source first and newest first. Takes the queue the machine publishes (attest.json: queue.checkout lists checksums or paths) and the journals; prints for each machine the newest and oldest place of the files, how many newer source entries wait, and how the queue moved. Reads the hub only. Usage: python3 -I ahead-of.py <list.json> <g1-m21> ..."""
import glob,json,os,sys,time
O="/Users/Shared/semio-store/v1/origins/";P=json.load(open(sys.argv[1],encoding="utf8"));SRC={"rs","ts","tsx","mts","cts","mjs","cjs","js","py","toml","json","c","h","cpp","go"};N={"Cargo.lock"}
E={};T=time.time()-30*3600
for f in glob.glob(O+"g1-*/segments/*.jsonl"):
    if os.path.getmtime(f)<T:continue
    for l in open(f,encoding="utf8",errors="replace"):
        d=json.loads(l)
        if d["hlc"]>E.get(d["path"],("",))[0]:E[d["path"]]=(d["hlc"],d.get("sha256"))
def cls(p):
    if p.startswith(".git/objects/"):return 3
    if p.startswith(".git/"):return 2
    n=p.rsplit("/",1)[-1];return 0 if n in N or n.rsplit(".",1)[-1] in SRC and "." in n[1:] else 1
S={}
for p,(h,s) in E.items():S.setdefault(s,[]).append((h,p))
for m in sys.argv[2:]:
    a=json.load(open(O+m+"/attest.json"));q=a["queue"];k={x:(len(v) if isinstance(v,list) else v) for x,v in q.items()};b=set(q.get("blobs") or [])
    w=[(h,p) for s in b for h,p in S.get(s,[])];src=[x for x in w if cls(x[1])==0];mine=[(E[p][0],p) for p in P if p in E];inq=[x for x in mine if E[x[1]][1] in b];lo=min(x[0] for x in mine)
    print(time.strftime("%T"),m,k,"| known by checksum",len(w),"source",len(src),"| of my",len(P),"still in its queue",len(inq),"| newer source waiting before the oldest of them",sum(1 for h,p in src if h>lo and p not in P),"of these tickets",sum(1 for h,p in src if h>lo and "🎫️tickets/" in p))

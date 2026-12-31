"""🧭️ Read only: what each worker's replica lacks of the journal now, and whether it would still hold everything a test of the repo library can read. At every reading (6 s apart, or BEHIND_EVERY seconds): the events after the cursors a worker attests (whole journal of every origin), counted in all, below the coarse reach (the framework's repo product, the framework's modules, files of the root folder) and below the narrow one (the repo product's library and the process modules). Usage: python3 -I behind-by-reach.py <seconds> [machine...]"""
import collections,json,os,sys,time
B="/Users/Shared/semio-store/v1/origins/";E=float(os.environ.get("BEHIND_EVERY",6));end=time.time()+float(sys.argv[1]);W=sys.argv[2:] or [f"g1-m{n:02d}" for n in(2,6,7,8,10,11,14,15,16,17,18,20,21,22)]
coarse=lambda p:p.startswith(("🧰️framework/🛍️products/🦑️repo/","🧰️framework/🔨️modules/")) or "/" not in p
narrow=lambda p:p.startswith(("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/","🧰️framework/🔨️modules/🏃️process/","🧰️framework/🔨️modules/🧬️schema/","🧰️framework/🔨️modules/📁️filesystem/")) or "/" not in p
def missing(cursors):
    out=[]
    for o in os.listdir(B):
        d=B+o+"/segments/"
        try:names=sorted(n for n in os.listdir(d) if n.endswith(".jsonl") and n[:-6].isdigit())
        except OSError:continue
        c=cursors.get(o)
        if c is None:continue
        for n in names:
            s=int(n[:-6])
            if s<c["segment"]:continue
            with open(d+n,"rb") as f:
                if s==c["segment"]:f.seek(c["bytes"])
                for l in f.read().split(b"\n"):
                    try:out.append(json.loads(l).get("path",""))
                    except ValueError:pass
    return out
S=collections.defaultdict(list)
while True:
    for w in W:
        try:a=json.load(open(B+w+"/attest.json"))
        except (OSError,ValueError):continue
        m=missing(a["cursors"]);S[w].append((time.time()-a["wallMs"]/1000,len(m),sum(map(coarse,m)),sum(map(narrow,m)),(a.get("latency")or{}).get("applyMs",{}).get("p50")))
    if time.time()>end-E:break
    time.sleep(E)
ready=[sum(v[i][k]==0 for v in S.values() if i<len(v)) for k in(1,2,3) for i in range(max(map(len,S.values())))];n=len(ready)//3
for k,name in enumerate(("whole tree","coarse","narrow")):r=sorted(ready[k*n:(k+1)*n]);print("machines ready at once,",name,"| median",r[n//2],"lowest",r[0],"highest",r[-1],"of",len(S))
print("machine | readings | covers all | covers coarse reach | covers narrow reach | last: missing all, coarse, narrow | its age s | apply p50 s")
for w,v in S.items():n=len(v);l=v[-1];print(w,n,*(f"{100*sum(x[k]==0 for x in v)//n}%" for k in(1,2,3)),l[1:4],round(l[0]),round((l[4] or 0)/1000,1))

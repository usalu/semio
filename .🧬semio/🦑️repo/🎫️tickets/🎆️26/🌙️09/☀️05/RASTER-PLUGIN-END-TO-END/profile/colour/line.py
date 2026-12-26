import json,sys,collections
pre=sys.argv[1]
ps=[json.load(open(f"{pre}-w{i}.cpuprofile")) for i in (0,2)]
t0=min(p["startTime"] for p in ps)
rows=[]
for p in ps:
    by={n["id"]:n for n in p["nodes"]};par={c:n["id"] for n in p["nodes"] for c in n.get("children",[])};at=p["startTime"]-t0
    bins=collections.defaultdict(collections.Counter)
    for s,d in zip(p["samples"],p["timeDeltas"]):
        at+=d
        f=by[s]["callFrame"]["functionName"]
        if f in("(idle)","(program)"):continue
        c=s;tag="other"
        while c is not None:
            n=by[c]["callFrame"]["functionName"]
            if n=="renderFrame":tag="frame";break
            if n=="inflateStep":tag="inflate";break
            if n=="advance":tag="advance"
            c=par.get(c)
        bins[int(at//2e6)][tag]+=d
    rows.append(bins)
n=max(max(b) for b in rows if b)
print("2s-bin  page(frame/advance+inflate/other)  worker")
for i in range(n+1):
    p,w=rows[0][i],rows[1][i]
    print("%3d  %4.1f %4.1f %4.1f   %4.1f"%(i*2,p["frame"]/1e6,(p["advance"]+p["inflate"])/1e6,p["other"]/1e6,sum(w.values())/1e6))

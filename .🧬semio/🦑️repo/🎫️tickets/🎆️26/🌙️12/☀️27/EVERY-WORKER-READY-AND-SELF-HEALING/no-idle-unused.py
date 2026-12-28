"""Reserved-but-unused memory per worker from the samples of no-idle-sample.py (grants.json: booked minus held, listed rows; an unmeasured grant counts as unused). Arguments: samples.jsonl."""
import collections,json,statistics,sys,time
W=collections.defaultdict(list);ops=collections.Counter();un=collections.Counter()
for line in open(sys.argv[1]):
    r=json.loads(line);g=r["grants"];h=r["host"]
    if not g or not h or r["atMs"]-g["atMs"]>180000: continue
    rows=g["top"];unused=sum(max(0,x["bookedMegabytes"]-(x["observedMegabytes"] or 0)) for x in rows);unmeasured=sum(x["bookedMegabytes"] for x in rows if x["observedMegabytes"] is None)
    for x in rows:
        ops[x["operation"]]+=max(0,x["bookedMegabytes"]-(x["observedMegabytes"] or 0))
    W[r["worker"]].append((g["count"],g["reservedMegabytes"],g["bookedMegabytes"],unused,unmeasured,h["memory"]["availableMegabytes"],r["sample"],len(rows)))
md=lambda i,v:int(statistics.median(x[i] for x in v))
print("worker n grants reserved booked unused unmeasured available")
for w in sorted(W): v=W[w];print(w,len(v),md(0,v),md(1,v),md(2,v),md(3,v),md(4,v),md(5,v),"max unused",max(x[3] for x in v))
per=collections.Counter()
for v in W.values():
    for x in v: per[x[6]]+=x[3]
cnt=collections.Counter(x[6] for v in W.values() for x in v)
print("fleet unused per sample",[(s,per[s],cnt[s]) for s in sorted(per)])
tot=sum(ops.values());print("unused by operation",[(k,int(100*v/tot)) for k,v in ops.most_common(8)])
print("listed rows capped:",sum(x[0]>x[7] for v in W.values() for x in v),"of",sum(len(v) for v in W.values()))

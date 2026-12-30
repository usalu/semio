"""🔐️ Read only: who holds the inputs in the cache host's store: every lease of the ledger (`v1/x`), latest line per blob and holder, against the objects on disk; ages, whether it was released, and how many bytes have no released or expired holder."""
import json,os,glob,time,collections
D=os.path.expanduser("~/.cache/semio/cas/v1/");now=time.time()*1000;last={};first={}
for f in glob.glob(D+"x/*.jsonl"):
    for l in open(f,errors="replace"):
        try:r=json.loads(l)
        except ValueError:continue
        k=(r["d"],r.get("h",""));o=last.get(k)
        if o is None or (r["a"],r.get("x",0))>=(o["a"],o.get("x",0)):last[k]=r
        first[k]=min(first.get(k,1e18),r["a"])
size={}
for s in os.listdir(D+"o"):
    for e in os.scandir(D+"o/"+s):
        try:size[s+e.name]=e.stat().st_blocks*512
        except OSError:pass
live=collections.defaultdict(list)
for (d,h),r in last.items():
    if d in size and r["u"]>now:live[d].append((h,r,first[(d,h)]))
tot=sum(size.values());G=1e9
held=sum(size[d] for d in live);print(time.strftime("%H:%M:%S"),"store GB",round(tot/G,2),"| with a lease in force",round(held/G,2),"GB in",len(live),"blobs")
grace=sum(size[d] for d,v in live.items() if all(r.get("x") for _,r,_ in v));print("  of it released, in its minute of grace:",round(grace/G,2),"GB")
op=lambda h:h.startswith("op-");un=lambda h:h==""
kinds=collections.Counter();ages=collections.Counter();hold=collections.Counter()
for d,v in live.items():
    act=[(h,r,a) for h,r,a in v if not r.get("x")]
    if not act:continue
    k="scheduler operation" if any(op(h) for h,_,_ in act) else "requester only" if any(not un(h) for h,_,_ in act) else "no name";kinds[k]+=size[d]
    age=(now-max(r["a"] for _,r,_ in act))/6e4;ages["%s, last renewed %s"%(k,"under 2 min" if age<2 else "2 to 10 min" if age<10 else "10 to 20 min" if age<20 else "over 20 min")]+=size[d]
    for h,_,_ in act:hold[h]+=size[d]
print("not released, by holder:",{k:round(v/G,2) for k,v in kinds.items()});[print("  ",k,round(v/G,2),"GB") for k,v in ages.most_common()]
print("holders in force",len(hold),"| scheduler operations",sum(op(h) for h in hold))
rel=collections.Counter("released" if last[k].get("x") else "expired without a release" if last[k]["u"]<=now else "in force" for k in last)
hs=collections.defaultdict(set)
for (d,h),r in last.items():hs[h].add("released" if r.get("x") else "expired" if r["u"]<=now else "in force")
c=collections.Counter(("operation " if op(h) else "requester ")+("released" if v=={"released"} else "/".join(sorted(v))) for h,v in hs.items() if h);print("holders in the ledger:",dict(c))
json.dump({h:v for h,v in hold.items() if op(h)},open("/private/tmp/claude-501/s/471209934709/scratchpad/ops.json","w"))

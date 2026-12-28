import json,glob,collections,time
first={};dec=collections.defaultdict(list)
for l in open(".cache/b/r/m/u/x/offload.jsonl"):
    x=json.loads(l)
    if x["kind"]=="offload-declined" and "mutation derive" in str(x.get("detail")): dec[x["crate"]].append((x["atMs"],x["key"],x.get("lane")))
seen=collections.defaultdict(list);kinds=collections.Counter()
for f in glob.glob(".cache/b/r/m/u/x/p*.jsonl"):
    for l in open(f):
        try:x=json.loads(l)
        except: continue
        kinds[x.get("kind")]+=1
        if x.get("crate") in dec: seen[x["crate"]].append((x["atMs"],x["kind"],f[-10:-6]))
print(kinds.most_common(14))
before=0;after=collections.Counter();lanes=collections.Counter()
for c,r in dec.items():
    t=r[0][0]; lanes[r[0][2]]+=1
    b=[k for a,k,_ in seen[c] if a<t-600000]
    if b: before+=1; after.update(set(b))
print(len(dec),"crates; had an earlier event >10 min before:",before,after.most_common(6)); print("lanes",lanes)
h=collections.Counter(time.strftime("%d %H",time.localtime(r[0][0]/1000)) for r in dec.values());print(sorted(h.items()))

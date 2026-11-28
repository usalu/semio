import json,glob,collections,statistics
R="/Users/ueli/Documents/semio/.cache/b/r/m/u/"
ev=[]
for f in glob.glob(R+"x/p*.jsonl")+[R+"x/e5auto.jsonl",R+"x/g.jsonl"]:
    for l in open(f):
        try:r=json.loads(l)
        except:continue
        if 'key' in r and 'kind' in r:ev.append(r)
med=collections.defaultdict(list)
for r in ev:
    if r['kind']=='miss':med[r['crate']].append(r['milliseconds'])
aw=[r for r in ev if r['kind']=='hit' and r.get('reason')=='after-wait']
w=sorted(r['waitedMs'] for r in aw)
q=lambda a,p:a[min(len(a)-1,int(p*len(a)))]
print("after-wait waited ms p50 p90 p99 max",q(w,.5),q(w,.9),q(w,.99),w[-1])
ratio=sorted(r['waitedMs']/max(1,statistics.median(med[r['crate']])) for r in aw if r['crate'] in med)
print("waited / median compile p50 p90 p99",round(q(ratio,.5),2),round(q(ratio,.9),2),round(q(ratio,.99),2))
for f in (1,2,3,4,8):print(f"factor {f}: waits above factor*median compile {sum(1 for x in ratio if x>f)} of {len(ratio)}, their wait s {sum(x for x in ratio if x>f)*0:.0f}")
big=sorted(aw,key=lambda r:-r['waitedMs'])[:5];print([(r['crate'],r['waitedMs']) for r in big])
# lock waits that did not end in hit after-wait (i.e. waiter compiled itself after the holder failed)
lw=[r for r in ev if r['kind']=='lock-wait'];print("lock-wait",len(lw),"after-wait hits",len(aw),"waits that ended in a compile (holder failed, did not publish or not servable):",len(lw)-len(aw))

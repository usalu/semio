import json,glob,collections,statistics
R="/Users/ueli/Documents/semio/.cache/b/r/m/u/"
ev=[]
for f in glob.glob(R+"x/p*.jsonl")+[R+"x/e5auto.jsonl",R+"x/g.jsonl"]:
    for l in open(f):
        try:r=json.loads(l)
        except:continue
        if 'key' in r and 'kind' in r:ev.append(r)
by=collections.defaultdict(list);pub=collections.defaultdict(list);hit=collections.defaultdict(list)
for r in ev:
    if r['kind']=='miss':by[r['key']].append(r)
    if r['kind']=='publish':pub[r['key']].append(r['atMs'])
gaps=[];same=other=0;sec_same=sec_other=0;g=collections.Counter()
for k,v in by.items():
    v.sort(key=lambda r:r['atMs'])
    for a,b in zip(v,v[1:]):
        gap=(b['atMs']-b['milliseconds']-a['atMs'])/3600e3
        lane='same' if a['lane']==b['lane'] else 'other'
        if lane=='same':same+=1;sec_same+=b['milliseconds']/1000
        else:other+=1;sec_other+=b['milliseconds']/1000
        bucket='<1m' if gap<1/60 else '<10m' if gap<1/6 else '<1h' if gap<1 else '<6h' if gap<6 else '<24h' if gap<24 else '>=24h'
        g[bucket]+=1
print("extra compiles same lane",same,round(sec_same),"s; other lane",other,round(sec_other),"s")
print("gap buckets between end of earlier compile and start of next",dict(g))
# unique-lane variants: the 24% class: other slot - skip. Compile s totals
tot=sum(r['milliseconds'] for v in by.values() for r in v)/1000
print("total compile s",round(tot))

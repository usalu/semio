import json,glob,collections,sys,statistics,datetime
R="/Users/ueli/Documents/semio/.cache/b/r/m/u/"
ev=[]
for f in glob.glob(R+"x/p*.jsonl")+glob.glob(R+"x/e5auto.jsonl")+glob.glob(R+"x/g.jsonl"):
    for l in open(f):
        try:r=json.loads(l)
        except:continue
        if 'key' in r and 'kind' in r:ev.append(r)
t0=min(r['atMs'] for r in ev);t1=max(r['atMs'] for r in ev)
print("span h",(t1-t0)/3600e3,datetime.datetime.fromtimestamp(t0/1000),datetime.datetime.fromtimestamp(t1/1000),"events",len(ev))
kinds=collections.Counter(r['kind'] for r in ev);print(dict(kinds.most_common(8)))
miss=[r for r in ev if r['kind']=='miss']
by=collections.defaultdict(list)
for r in miss:by[r['key']].append(r)
# compile interval: [at-ms, at]
pairs=0;pairsec=0.0;keys=0;detail=[]
for k,v in by.items():
    if len(v)<2:continue
    v.sort(key=lambda r:r['atMs']-r['milliseconds'])
    hit=False
    for i in range(len(v)):
        for j in range(i+1,len(v)):
            a0,a1=v[i]['atMs']-v[i]['milliseconds'],v[i]['atMs'];b0,b1=v[j]['atMs']-v[j]['milliseconds'],v[j]['atMs']
            ov=min(a1,b1)-max(a0,b0)
            if ov>0 and v[i]['lane']!=v[j]['lane'] or ov>0 and v[i]['pid']!=v[j]['pid']:
                pairs+=1;pairsec+=ov/1000;hit=True;detail.append((v[i]['crate'],ov/1000,v[i]['lane'],v[j]['lane'],v[j]['waitedMs']))
    keys+=hit
tot=sum(r['milliseconds'] for r in miss)/1000
print(f"miss events {len(miss)} distinct keys {len(by)} compile s {tot:.0f}")
print(f"overlapping duplicate compiles of one key (same machine, different process): pairs {pairs} keys {keys} overlapped s {pairsec:.0f}")
print(sorted(detail,key=lambda d:-d[1])[:8])
# repeats (non-overlapping): same key compiled again
rep=[(len(v)-1,sum(x['milliseconds'] for x in v[1:])/1000) for v in by.values() if len(v)>1]
print("keys compiled more than once",len(rep),"extra compiles",sum(a for a,b in rep),"extra s",sum(b for a,b in rep))
# claim wait outcomes
lw=[r for r in ev if r['kind']=='lock-wait'];print("lock-wait events",len(lw),"sum waited s",sum(r['waitedMs'] for r in lw)/1000)
aw=[r for r in ev if r['kind']=='hit' and (r.get('reason') or '')=='after-wait']
print("hits after local wait",len(aw),"waited s",sum(r['waitedMs'] for r in aw)/1000)
# typical compile time of those keys: median miss ms for same crate
med=collections.defaultdict(list)
for r in miss:med[r['crate']].append(r['milliseconds'])
saved=sum(statistics.median(med[r['crate']]) for r in aw if r['crate'] in med)/1000
nomed=sum(1 for r in aw if r['crate'] not in med)
print(f"compile s the local claim avoided (median crate compile of {len(aw)-nomed} of them) {saved:.0f}; waiters spent {sum(r['waitedMs'] for r in aw)/1000:.0f} s waiting; no-median {nomed}")
# stage: after-wait for keys that nobody on this machine ever compiled (holder was offloaded or other)
mk={r['key'] for r in miss}
print("after-wait hits whose key has a local miss event",sum(1 for r in aw if r['key'] in mk))
tm=[r for r in ev if r['kind']=='lock-timeout'];print("lock timeouts",len(tm))
# fleet claims
fc=collections.Counter((r['kind'],(r.get('reason') or '')[:20]) for r in ev if r['kind'].startswith('remote-') and r['kind'] in('remote-claim','remote-wait','remote-hit'))
print(dict(fc))
rh=[r for r in ev if r['kind']=='remote-hit' and (r.get('reason') or '') in('awaited','stored')]
print("remote hits after waiting on another machine",len(rh),"waited s",sum(r['waitedMs'] for r in rh)/1000)
rw=[r for r in ev if r['kind']=='remote-wait'];print("remote-wait timeouts",len(rw),[ (r['crate'],r['waitedMs']) for r in rw])
ws=[r for r in ev if r['kind']=='remote-skip' and (r.get('reason') or '').startswith('waiters-full')];print("waiters-full",len(ws))
# same-key-again after remote hit window: how many miss events happened while another remote-claim for same key was held by another machine? not readable

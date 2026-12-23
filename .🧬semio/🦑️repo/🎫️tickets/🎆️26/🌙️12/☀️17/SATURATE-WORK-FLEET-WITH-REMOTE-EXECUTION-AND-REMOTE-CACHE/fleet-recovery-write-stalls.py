import re,json,datetime as dt,os,statistics as S
L=[]
for f in ('.cache/f/sidecars/build-cache.log.1','.cache/f/sidecars/build-cache.log'): L+=open(f,errors='replace').read().split('\n')
pr=[]
for l in L:
    m=re.match(r'(2026-12-23T\S+?)Z load profile of 60 s: (\d+).*?read (\d+)(?: \(.*?max ([\d.]+) ms\))?.*?write (\d+) \(p50 (\S+) p95 (\S+) p99 (\S+) max ([\d.]+) ms\).*?refused (\d+).*?peak (\d+) running',l)
    if m:
        g=m.groups(); pr.append(dict(t=dt.datetime.fromisoformat(g[0]).replace(tzinfo=dt.timezone.utc).timestamp(),reads=int(g[2]),rmax=float(g[3] or 0),writes=int(g[4]),p99=float(g[7]),wmax=float(g[8]),peak=int(g[10])))
col=[]
for f in ('guard-collections.jsonl.1','guard-collections.jsonl'):
    p=os.path.expanduser('~/.cache/semio/cas/v1/'+f)
    for l in open(p):
        d=json.loads(l); col.append(d)
t0=pr[0]['t']; col=[c for c in col if c['atMs']/1000>=t0]
def has(p,pred): return any(p['t']-60-30<=c['atMs']/1000<=p['t'] and pred(c) for c in col)
def show(name,sel):
    a=[p for p in pr if sel(p)]
    if a: print(f"{name:34} n={len(a):3} wmax median {S.median(p['wmax'] for p in a)/1000:5.1f}s  >5s {100*sum(p['wmax']>5000 for p in a)//len(a)}%  >15s {100*sum(p['wmax']>15000 for p in a)//len(a)}%")
show('all minutes',lambda p:True)
show('collection freeing bytes',lambda p:has(p,lambda c:(c['freedBytes'] or 0)>0))
show('no freeing collection',lambda p:not has(p,lambda c:(c['freedBytes'] or 0)>0))
show('any automatic guard record',lambda p:has(p,lambda c:c['automatic']))
show('no automatic record',lambda p:not has(p,lambda c:c['automatic']))
w=sorted(p['writes'] for p in pr); q=[w[len(w)*i//4] for i in (1,2,3)]
show(f'writes/min < {q[0]}',lambda p:p['writes']<q[0]); show(f'writes/min >= {q[2]}',lambda p:p['writes']>=q[2])
show('writes >= 1 and < 200',lambda p:1<=p['writes']<200)
show('p99 <= 200ms',lambda p:p['p99']<=200); show('p99 > 1000ms',lambda p:p['p99']>1000)
show('read max >5s',lambda p:p['rmax']>5000)
rm=sum(p['rmax']>5000 for p in pr); print('minutes read max>5s',rm,'of',len(pr))
import collections
print(collections.Counter((c['trigger'],c['action'],c['status']) for c in col).most_common(6))

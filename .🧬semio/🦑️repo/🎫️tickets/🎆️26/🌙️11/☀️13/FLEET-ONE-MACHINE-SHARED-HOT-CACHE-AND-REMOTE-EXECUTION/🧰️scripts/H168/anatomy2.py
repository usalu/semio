import json,glob,collections,sys,os,datetime,statistics
R="/Users/ueli/Documents/semio/.cache/b/r/m/u/"
OUT=sys.argv[1]
L=[]
for f in ["y/lookups.1.jsonl","y/lookups.jsonl"]:
    for l in open(R+f):
        try:L.append(json.loads(l))
        except:pass
L.sort(key=lambda r:r['atMs'])
ev=collections.defaultdict(lambda:collections.defaultdict(list))
for f in glob.glob(R+"x/*.jsonl"):
    for l in open(f):
        try:r=json.loads(l)
        except:continue
        ev[r['key']][r['kind']].append(r)
out=[]
def P(s=""):out.append(s)
def evs(r):
    o=collections.defaultdict(list)
    for k in {r['key'],r.get('remote')}:
        if k:
            for kind,v in ev.get(k,{}).items():o[kind]+=v
    return o
def ms(r):
    e=evs(r).get('miss',[]);return e[0]['milliseconds']/1000 if e else 0
by=collections.defaultdict(list)
for r in L:by[r['crate']].append(r)
# A. same-key-again cause
P("== A same-key-again: was the earlier compile of that key uploaded?")
seen={};c=collections.Counter();cs=collections.Counter()
for r in L:
    k=r['key']
    if r['outcome']=='miss' and k in seen:
        e=evs(seen[k]);up=[x for x in e.get('remote-publish',[])];sk=[(x.get('reason') or '')[:28] for x in e.get('remote-skip',[])]
        lab='uploaded' if up else ('skip:'+sk[0] if sk else 'no-upload-event')
        lab+=" / "+("other-lane" if seen[k]['lane']!=r['lane'] else "same-lane")
        c[lab]+=1;cs[lab]+=ms(r)
    seen.setdefault(k,r)
for k,v in c.most_common():P(f"{k}\t{v}\t{cs[k]:.0f}s")
# B. extern-only misses: did the dependency's key change?
P("== B extern-diff misses: what happened to the changed dependency X in the interval")
cls=collections.Counter();clss=collections.Counter();ex=collections.defaultdict(list)
for crate,rs in by.items():
    for i,r in enumerate(rs):
        if r['outcome']!='miss':continue
        sl=[p for p in rs[:i] if p.get('slot')==r.get('slot') and p['key']!=r['key']]
        if not sl:continue
        p=sl[-1]
        d=[n for n in set(p['components'])|set(r['components']) if p['components'].get(n)!=r['components'].get(n)]
        if not d or any(not n.startswith('extern:') for n in d):continue
        for n in d:
            X=n[7:];xr=[y for y in by.get(X,[]) if p['atMs']<y['atMs']<=r['atMs']]
            xr_before=[y for y in by.get(X,[]) if y['atMs']<=p['atMs']]
            keys={y['key'] for y in xr}
            kb={y['key'] for y in xr_before[-3:]}
            if not by.get(X):lab='dependency never looked up in this log (registry/host/other machine)'
            elif not xr:lab='dependency had no lookup in the interval (built elsewhere or restored without lookup)'
            elif keys<=kb and keys:lab='SAME key as before, other output digest (non-determinism or copy difference)'
            else:
                srcchg=any(y['components'].get('source')!=(xr_before[-1]['components'].get('source') if xr_before else None) for y in xr)
                lab='dependency key changed: own source '+('changed' if srcchg else 'unchanged (it cascaded itself)')
            cls[lab]+=1;ex[lab].append((r['crate'],X))
for k,v in cls.most_common():P(f"{k}\t{v}\t{[a for a in ex[k][:3]]}")
# C. digest consistency: one X key -> several output digests seen by dependents
P("== C one dependency key seen with several output digests")
lane_rows=collections.defaultdict(list)
for r in L:lane_rows[r['lane']].append(r)
m=collections.defaultdict(lambda:collections.defaultdict(set))
for lane,rs in lane_rows.items():
    last={}
    for r in rs:
        last.setdefault(r['crate'],[]).append(r)
        for n,dg in r['components'].items():
            if not n.startswith('extern:'):continue
            X=n[7:]
            xs=[y for y in last.get(X,[])]
            if len({y.get('slot') for y in xs})!=1:continue
            m[(X,xs[-1]['key'])][dg].add(lane)
multi=[(k,v) for k,v in m.items() if len(v)>1]
P(f"(dependency,key) pairs {len(m)}, with >1 digest: {len(multi)}")
for k,v in sorted(multi,key=lambda kv:-len(kv[1]))[:12]:P(f"{k[0]}\t{len(v)} digests\t{ {d[:6]:sorted(l) for d,l in v.items()} }")
# D. variants
P("== D variant misses (same crate, other slot): which parts differ")
vc=collections.Counter();vs=collections.Counter()
for crate,rs in by.items():
    for i,r in enumerate(rs):
        if r['outcome']!='miss' or any(p.get('slot')==r.get('slot') for p in rs[:i]) or not rs[:i]:continue
        best=None
        for p in rs[:i]:
            d={n for n in set(p['components'])|set(r['components']) if p['components'].get(n)!=r['components'].get(n)}
            if best is None or len(d)<len(best):best=d
        sig=[]
        if 'toolchain' in best:sig.append('toolchain')
        for n in ('args.target','args.codegen','args.kind','args.features','args.cfg','args.unstable'):
            if n in best:sig.append(n[5:])
        if 'cargo' in best:sig.append('cargo')
        vc[tuple(sig)]+=1;vs[tuple(sig)]+=ms(r)
for k,v in vc.most_common(12):P(f"{'+'.join(k) or 'none'}\t{v}\t{vs[k]:.0f}s")
# E. per hour new-key counts for own-source edits
P("== E hourly own-source change count (distinct crates)")
h=collections.defaultdict(set)
for crate,rs in by.items():
    last=None
    for r in rs:
        s=r['components'].get('source')
        if last is not None and s!=last:h[datetime.datetime.fromtimestamp(r['atMs']/1000).strftime('%H')].add(crate)
        last=s
P(str({k:len(v) for k,v in sorted(h.items())}))
open(OUT+"/anatomy2.txt","w").write("\n".join(out));print("\n".join(out))

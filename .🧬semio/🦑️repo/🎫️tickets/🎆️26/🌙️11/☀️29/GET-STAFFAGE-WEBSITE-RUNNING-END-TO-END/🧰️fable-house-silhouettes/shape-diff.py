import json,sys,re,collections
def pts(s):
    k=s.get('kind')
    if k=='poly': return s['points']
    if k=='path': return [[float(u),float(v)] for u,v in re.findall(r'(-?[\d.]+(?:e-?\d+)?)[ ,](-?[\d.]+(?:e-?\d+)?)',s['d'])]
    if k=='rect': return [[s['x'],s['y']],[s['x']+s['w'],s['y']+s['h']]]
    if k=='ellipse': return [[s['cx']-s['rx'],s['cy']-s['ry']],[s['cx']+s['rx'],s['cy']+s['ry']]]
    if k=='capsule': r=max(s['r0'],s['r1']); return [[min(s['x0'],s['x1'])-r,min(s['y0'],s['y1'])-r],[max(s['x0'],s['x1'])+r,max(s['y0'],s['y1'])+r]]
    return []
def bb(s):
    p=pts(s)
    if not p: return None
    return (min(q[0] for q in p),min(q[1] for q in p),max(q[0] for q in p),max(q[1] for q in p))
a=json.load(open(sys.argv[1]))['asset']; b=json.load(open(sys.argv[2]))['asset']
tot=collections.Counter()
def cmp(tag,A,B):
    ia={s['id']:s for s in A if 'id' in s}; ib={s['id']:s for s in B if 'id' in s}
    for i in ia.keys()-ib.keys(): print(tag,'REMOVED',i); tot['removed']+=1
    for i in ib.keys()-ia.keys(): print(tag,'ADDED',i,ib[i].get('kind'),ib[i].get('role')); tot['added']+=1
    for i in ia.keys()&ib.keys():
        x,y=ia[i],ib[i]
        if x==y: continue
        gx={k:v for k,v in x.items() if k!='z'}; gy={k:v for k,v in y.items() if k!='z'}
        if gx==gy: tot['z-only']+=1; continue
        ba,bbx=bb(x),bb(y)
        dm=max(abs(p-q) for p,q in zip(ba,bbx)) if ba and bbx else None
        keys=[k for k in set(gx)|set(gy) if gx.get(k)!=gy.get(k)]
        tot['changed']+=1
        if '-q' not in sys.argv or (dm is None or dm>0.0005) or set(keys)-{'points','d'}: print(tag,'CHANGED',i,keys,'bbox delta',None if dm is None else round(dm,4), x.get('kind'),'->',y.get('kind'))
for sc in ('50','100','200','500'):
    ra,rb=a['representations'][sc],b['representations'][sc]
    for v in ('elevation','front','plan'): cmp(f'{sc} {v}',ra['geometry'][v],rb['geometry'][v])
    da={d['id']:d for d in ra.get('drawings',[])}; db={d['id']:d for d in rb.get('drawings',[])}
    for i in da.keys()&db.keys(): cmp(f'{sc} drawing {i}',da[i].get('geometry',da[i].get('shapes',[])),db[i].get('geometry',db[i].get('shapes',[])))
    va={s['id']:s for s in a['volumes'][sc].get('body',[])}; vb={s['id']:s for s in b['volumes'][sc].get('body',[])}
    for i in va.keys()&vb.keys():
        if va[i]!=vb[i]: print(sc,'SOLID CHANGED',i,[k for k in set(va[i])|set(vb[i]) if va[i].get(k)!=vb[i].get(k)]); tot['solid']+=1
    for i in va.keys()^vb.keys(): print(sc,'SOLID ADDED/REMOVED',i)
ka={k:v for k,v in a.items() if k not in('representations','volumes')}; kb={k:v for k,v in b.items() if k not in('representations','volumes')}
for k in ka:
    if ka[k]!=kb.get(k): print('TOP-LEVEL CHANGED',k)
for sc in ('50','100','200','500'):
    for k in set(a['representations'][sc])|set(b['representations'][sc]):
        if k not in('geometry','drawings') and a['representations'][sc].get(k)!=b['representations'][sc].get(k): print(sc,'REP KEY CHANGED',k)
    for k in set(a['volumes'][sc])|set(b['volumes'][sc]):
        if k!='body' and a['volumes'][sc].get(k)!=b['volumes'][sc].get(k): print(sc,'VOLUME KEY CHANGED',k)
print(dict(tot))

import json,glob,os,datetime,pickle
exec(open('risk.py').read().split("rows.sort()")[0])
RB='/Users/ueli/.l-H403/3f08bbea4d32/rollback/'
# map each landed rollback point to batch: by apply time within batch (s,e]
ents=[]
for d in glob.glob(RB+'*'):
    rj=json.load(open(d+'/rollback.json'));t=rj['atMs']/1000
    if t<lo: continue
    ents.append((t,rj['id'],[e['path'] for e in rj['entries']]))
ents.sort()
for t,i,paths in ents:
    cand=[r for r in rows if r[0]-60<=t<=r[1]+60]
    if not cand: print('NOBATCH',i);continue
    s,e,b,Ps,reb,C=min(cand,key=lambda r:abs(r[1]-t))
    hits=[]
    for r in prom:
        if s<r['t']<t-5:
            for p in paths:
                if p in r.get('paths',[]): hits.append((FM(r['t']),p.replace('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/','B/')[-60:]))
    print(FM(t),i[:12],b,'start',FM(s),'snap',Ps['digest'][:6] if Ps else None,'intervening-changes',hits)

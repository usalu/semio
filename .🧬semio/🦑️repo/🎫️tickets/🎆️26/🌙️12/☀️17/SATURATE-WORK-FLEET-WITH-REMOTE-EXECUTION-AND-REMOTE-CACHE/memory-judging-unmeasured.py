import json,glob,collections,os
base=os.path.dirname(os.path.abspath(__file__))+'/🗑️generated'
seen={}
def add(origin,at,rows):
    for r in rows:
        key=(origin,r['operation'],r['priority'],r['reservedMegabytes'],round((at/1000-r['ageSeconds'])/5))
        g=seen.setdefault(key,{'o':origin,'op':r['operation'],'p':r['priority'],'res':r['reservedMegabytes'],'age':0,'measured':False,'booked':0,'label':r.get('label'),'n':0})
        g['age']=max(g['age'],r['ageSeconds']);g['n']+=1
        if r['observedMegabytes'] is not None: g['measured']=True
        else: g['booked']=max(g['booked'],r['bookedMegabytes'])
for l in open(base+'/memory/samples.jsonl'):
    d=json.loads(l);g=d.get('grants')
    if isinstance(g,str): g=json.loads(g)
    if g: add(g['origin'],g['atMs'],g.get('top',[]))
for p in glob.glob(base+'/memory-balance/*.grants.json'):
    try: g=json.load(open(p))
    except Exception: continue
    add(g['origin'],g['atMs'],g['top'])
rows=list(seen.values())
print('origins',len({g['o'] for g in rows}),'distinct grants',len(rows))
for least in (0,60,300):
    s=[g for g in rows if g['age']>=least];u=[g for g in s if not g['measured']]
    print('age>=',least,'total',len(s),'never measured',len(u))
    c=collections.Counter((g['op'],g['p']) for g in u);t=collections.Counter((g['op'],g['p']) for g in s)
    for k,v in c.most_common(): print('    ',k,v,'of',t[k],'booked max',max(g['booked'] for g in u if (g['op'],g['p'])==k))
u=sorted([g for g in rows if not g['measured'] and g['age']>=300],key=lambda g:-g['booked'])
for g in u[:15]: print(g['o'],g['op'],g['p'],'res',g['res'],'booked',g['booked'],'age',g['age'],g['label'])

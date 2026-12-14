import json,os,sys,time
O=os.environ.get('STORE','/Users/Shared/semio-store')+'/v1/origins/'
def find(x,pred,path=''):
    if isinstance(x,dict):
        for k,v in x.items():
            yield from find(v,pred,path+'.'+k)
            if pred(k): yield path+'.'+k,v
    elif isinstance(x,list):
        for i,v in enumerate(x): yield from find(v,pred,path+f'[{i}]')
now=time.time()*1000
rows=[]
for o in sorted(os.listdir(O)):
    f=O+o+'/attest.json'
    if not os.path.exists(f): continue
    try: a=json.load(open(f))
    except Exception: continue
    q=a.get('queue') or {}
    gaps=[str(v)[:60] for k,v in find(a.get('faults') or {},lambda k:False)]
    gapf=[k for k,v in find(a,lambda k:'gap' in k.lower())]
    fl=a.get('faults') or []
    kinds=sorted({f.get('kind') for f in fl if isinstance(f,dict)}) if isinstance(fl,list) else sorted(fl) if isinstance(fl,dict) else []
    stuck=[(k,v) for k,v in find(a,lambda k:'stuck' in k.lower())]
    fetch=[(k.split('.')[-1],v) for k,v in find(a,lambda k:'fetch' in k.lower() or 'held' in k.lower() or 'noroom' in k.lower().replace('-',''))]
    c=a.get('cursors') or {}
    rows.append((o.replace('g1-',''),int((now-a['wallMs'])/1000),a.get('manifestBasis'),a.get('manifestRows'),a.get('manifestDigest'),a.get('sync'),q.get('incoming'),a.get('expected'),a.get('files'),(a.get('unappliable') or {}).get('count'),','.join(k for k in kinds if k and ('gap' in k or 'manifest' in k or 'refold' in k)) or '-',stuck[:2] or '-',fetch[:3] or '-',a.get('manifestFinding') and 'FINDING' or '-'))
hdr=('origin','age s','basis','rows','digest','sync','queue','expected','files','unappl','faults(gap/manifest)','stuck','fetch/held','finding')
w=[max(len(str(r[i])) for r in rows+[hdr]) for i in range(len(hdr))]
for r in [hdr]+rows: print('  '.join(str(x).ljust(w[i])[:40] for i,x in enumerate(r)))
live=[r for r in rows if r[1]<300]
ds={r[4] for r in live if r[3] and r[2]!='none' }
print('\nrunning replicas (age<300 s):',len(live),' with a basis other than none:',sum(1 for r in live if r[2] not in (None,'none')),' distinct digests among them at equal rows:',len({(r[3],r[4]) for r in live if r[3]}))

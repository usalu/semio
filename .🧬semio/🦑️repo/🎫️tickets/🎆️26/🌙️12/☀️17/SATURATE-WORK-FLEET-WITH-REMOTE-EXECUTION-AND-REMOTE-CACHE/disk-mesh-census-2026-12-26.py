import json,sys,glob,os
G=1e9
def find(o,k):
    if isinstance(o,dict):
        if k in o: return o[k]
        for v in o.values():
            r=find(v,k)
            if r is not None: return r
    if isinstance(o,list):
        for v in o:
            r=find(v,k)
            if r is not None: return r
for f in sorted(glob.glob(os.path.join(sys.argv[1],'status-*.json'))):
    t=open(f).read()
    try: d=json.loads(t[t.find('{'):t.rfind('}')+1])
    except Exception as e: print(f,e,t[:300]); continue
    r=find(d,'census'); disk=find(d,'disk')
    print('==',os.path.basename(f)[7:-5],'free %.1f'%(find(d,'diskFreeBytes')/G) if find(d,'diskFreeBytes') else '')
    if not r: print('  no census'); continue
    print('  used %.1f containerfree %.1f'%(r['volume'].get('dataBytes',0)/G,r['volume'].get('containerFreeBytes',0)/G),'partial',r.get('partial'),'age_h %.1f'%((disk.get('censusAgeMs') or 0)/3.6e6))
    for row in r['rows'][:12]:
        if row['bytes']>1e9: print('  %6.1f %s %s'%(row['bytes']/G,row['rel'],row['state']))

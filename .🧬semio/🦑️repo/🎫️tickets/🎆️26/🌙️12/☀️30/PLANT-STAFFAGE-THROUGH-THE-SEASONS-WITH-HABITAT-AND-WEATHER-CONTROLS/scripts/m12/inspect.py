"""🔎️ Prints what an asset is made of: materials, bones, solids per scale by material and id prefix, shapes per view by id prefix."""
import json, sys, re, collections
S='/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage'
a=json.load(open(f'{S}/🗂️catalog/🌳️vegetation/{sys.argv[1]}/🔣️.json'))['asset']
print('keys',list(a.keys()))
print('dimensions',a['dimensions'])
print('summary',json.dumps(a.get('summary'),ensure_ascii=False)[:600])
for m in a['materials']: print('MAT',m['id'],m.get('colour'),m.get('title',{}).get('en'))
print('regions',[(r['id'],r['kind'],r['material']) for r in a['thermal']['regions']])
print('root',a['rig']['root'])
for b in a['rig']['bones']: print('BONE',json.dumps(b)[:230])
pre=lambda i: re.sub(r'[-_]?\d+$','',re.sub(r'\d+','#',i))
for sc,v in a['volumes'].items():
    print('VOL',sc,v['status'],len(v.get('body',[])))
    c=collections.Counter((s['material'],s['kind'],pre(s['id']),s['bone'] if len(sys.argv)>2 else '') for s in v.get('body',[]))
    for k,n in sorted(c.items()): print('   ',n,k)
for sc,r in a['representations'].items():
    print('REP',sc,r['status'], list(r.keys()))
    g=r.get('geometry',{})
    for view,shapes in g.items():
        if not isinstance(shapes,list): print('   ',view,type(shapes), list(shapes.keys())[:10] if isinstance(shapes,dict) else ''); continue
        c=collections.Counter((pre(s['id']),s.get('role'),s.get('material'),s.get('region'),s.get('kind')) for s in shapes)
        print('  ',view,len(shapes))
        if sc=='50':
            for k,n in sorted(c.items(),key=lambda x:str(x)): print('      ',n,k)
print('poses',[p['id'] for p in a.get('poses',[])] if isinstance(a.get('poses'),list) else list(a.get('poses',{}).keys()) if a.get('poses') else None, a.get('presentation'))

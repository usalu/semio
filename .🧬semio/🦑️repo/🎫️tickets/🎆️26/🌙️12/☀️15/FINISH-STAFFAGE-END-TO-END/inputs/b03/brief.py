import json,sys
from collections import Counter
S="🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/"
path,scale,vk=sys.argv[1],sys.argv[2],sys.argv[3]
d=json.load(open(S+path+"/🔣️.json"))['asset']
print(d['id'],d['dimensions'],d['presentation']['defaultPose'])
print('regions',[(r['id'],r.get('hidden')) for r in d['thermal']['regions']])
print('bones',[(b['id'],b.get('parent'),b.get('x'),b.get('y'),b.get('angleDeg'),b.get('abductionDeg',0),b.get('lengthM'),b['joint']['type'][:3]) for b in d['rig']['bones'] if not any(b['id'].startswith(p) for p in sys.argv[4:])])
r=d['representations'][scale]
print(scale,r['validRange'],r['pens'])
for v in r['geometry']:
    c=Counter((s['bone'] if len(sys.argv)<5 or not any(s['bone'].startswith(p) for p in sys.argv[4:]) else s['bone'][:6]+'*',s['role'],'F' if s['filled'] else 'o',s.get('region') or '+'.join(s.get('regions',[])),s.get('material'),s['kind'],s.get('penMm'),s.get('solid',{}).get('kind')) for s in r['geometry'][v])
    print(v,len(r['geometry'][v]),dict(c))
print('vol',vk,[(s['id'],s['kind'],s['bone'],s['tone'],s['material']) for s in d['volumes'][vk]['body'] if not any(s['id'].startswith(p) for p in sys.argv[4:])])
print(json.dumps({k:v['en'] for k,v in r['decisions'].items()},ensure_ascii=False)[:1500])
print('unavail',d['representations'][vk].get('reason',{}).get('en'))

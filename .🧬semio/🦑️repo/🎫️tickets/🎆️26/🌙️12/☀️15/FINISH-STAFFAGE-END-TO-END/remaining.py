from inspect_remaining import *
import math,copy
dec=json.JSONDecoder()
def edit(t,old,new,start=0):
 if old==new:return
 if isinstance(old,dict) and old.keys()==new.keys() or isinstance(old,list) and len(old)==len(new):
  pos=start+1
  for k in old if isinstance(old,dict) else range(len(old)):
   if isinstance(old,dict):pos=t.index(':',pos)+1
   pos=re.compile(r'\s*').match(t,pos).end()
   val,end=dec.raw_decode(t,pos)
   assert val==old[k]
   if val!=new[k]:edit(t,val,new[k],pos)
   pos=end+1
 else:
  end=dec.raw_decode(t,start)[1]
  patches.append((start,end,json.dumps(new,ensure_ascii=False)))
def save():
 t=p.read_text()
 assert json.loads(t)==old
 edit(t,old,doc)
 for x,y,z in sorted(patches,reverse=True):t=t[:x]+z+t[y:]
 assert json.loads(t)==doc and json.loads(p.read_text())==old
 p.write_text(t)
for n in sys.argv[1:]:
 p,a=get(n)
 old=json.loads(p.read_text())
 doc=copy.deepcopy(old)
 a=doc['asset']
 patches=[]
 V=a['volumes']
 g=a['representations']['500']['geometry']
 e,f,h=g.values()
 if n=='used-microwave-oven':
  for s in V['100']['body']:
   if s['id'].startswith('knob'):
    b=copy.deepcopy(s)
    b['profile'][1][0]=b['profile'][2][0]=.03
    V['200']['body'].append(b)
 if n=='glass-balustrade':
  e[0]['points']=[[0,-.15],[0,.15],[.025,.15],[.025,.04],[.125,.04],[.125,-.04],[.025,-.04],[.025,-.15]]
  e[1]['points']=[[.05,0],[.975,0]]
  e[2].update(cx=1,rx=.025,ry=.025)
  f[1]['h']=.925
  f[2].update(y=1.05,h=.05)
  h[1].update(x=-.025,w=.05)
 if n=='tilt-window':
  e[0].update(y=.025,h=1.174)
  e[1].update(h=.075)
  e[2].update(y=1.199,h=.075)
  e[3].update(x=0,w=.085)
  e[4].update(x=1.12,w=.085)
  f[0].update(x=-.36,w=.72)
  f[1].update(x=-.36,w=.72)
  f[2].update(x=.36,w=.09)
  f[3].update(w=.09)
  h[0].update(y=-.375,h=.75)
  h[1].update(y=.375,h=.075)
  h[2].update(h=.075)
  h.pop()
 if n=='domestic-cat':
  for s in e:
   if s['id']=='head':s['regions']=[s.pop('region'),'eyes','tongue','nose-skin']
   if s['id'].startswith('foot-'):s['regions']=[s.pop('region'),'pads']
 if n=='mallard-duck':
  for view in g.values():
   for s in view:
    if 'primary-blade-5' in s['id']:s['sections'].pop(0)
 for i in issues(n):
  if i['code']!='volumes-feature':continue
  scale=str(i['scale'])
  s=next(b for b in V[scale][i['list']] if b['id']==i['data']['solid'])
  id=s['id']
  m=i['measurements'][0]
  if m['limit']==20:continue
  d=round(math.ceil(m['limit']*10000-1e-8)/10000,5)
  if id.startswith('th-') and n.endswith('burner'):
   if 'cap-' in id:
    s['profile']=[[0,.008],[0,.02],[.04,.02],[.04,.008],[0,.008]]
   elif 'ring' in id:s['profile']=[[0,.0445],[0,.1],[.002,.1],[.002,.0445],[0,.0445]]
   else:s['sheet']=True
  elif s['kind']=='box':s['size']=[max(d,x) for x in s['size']]
  elif id=='stay-arc':
   s['from']=.35
   s['repeat']['translation'][2]=-.75
   s['profile']=[[.0086,1.1312],[.1759,1.1312],[.1759,1.1812],[.0086,1.1812]]
  elif id=='member-shoe':s['profile']=[[.015,-.0375],[.125,-.0375],[.125,.0375],[.015,.0375]]
  elif id=='grille-plate':s['from']=.56
  elif id=='bracket-upper':s['profile'][2][1]=s['profile'][3][1]=.04
  elif s['kind']=='ellipsoid':s['radii']=[max(d/2,x) for x in s['radii']]
  elif s['kind']=='capsule':s['r0']=.015
  elif s['kind']=='polyhedron':
   for pt in s['vertices']:pt[1]=round((pt[1]+.003)*1.5-.003,7)
  elif s['kind']=='loft':
   ss=s['sections']
   if 'secondary-' in id or 'web' in id or 'propatagium' in id:
    s['sheet']=True
    if 'secondary-' in id:
     for b in ss:b['ry']=round(b['ry']*2,7)
    continue
   if 'blade-' in id:continue
   length=sum(math.dist(u['at'],v['at']) for u,v in zip(ss,ss[1:]))
   if length<d:
    center=[(x+y)/2 for x,y in zip(ss[0]['at'],ss[-1]['at'])]
    for b in ss:b['at']=[round(c+(x-c)*(d+.0001)/length,7) for c,x in zip(center,b['at'])]
   for axis in ['rx','ry']:
    peak=max(b[axis] for b in ss)
    if peak<d/2:
     for b in ss:b[axis]=round(b[axis]*d/(2*peak),7)
 save()

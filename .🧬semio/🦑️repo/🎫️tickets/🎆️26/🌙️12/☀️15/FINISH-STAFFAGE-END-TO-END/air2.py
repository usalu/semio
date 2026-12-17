exec(open(__file__.replace('air2.py','remaining.py')).read().split("for n in sys.argv")[0])
def mul(q,r):
 x,y,z,w=q
 a,b,c,d=r
 return [w*a+x*d+y*c-z*b,w*b+y*d+z*a-x*c,w*c+z*d+x*b-y*a,w*d-x*a-y*b-z*c]
for n,m in [('circulation-pump','manga'),('desktop-monitor','manga'),('electric-fan-heater','manga'),('desktop-monitor','goofy'),('duct-fan','goofy'),('decentralised-hrv-fan','goofy')]:
 p=get(n)[0].parent/'🎭️styles'/m/'🔣️.json'
 old=json.loads(p.read_text())
 doc=copy.deepcopy(old)
 patches=[]
 r=doc['rendition']
 g=r['representations']['500']['geometry']
 bodies={s['id']:s for s in r['volumes']['500']['body']}
 e,f,h=g.values()
 if m=='manga':
  for l in g.values():
   for s in l:
    if s['kind']!='loft':continue
    b=bodies[s['id']]
    if 'transform' not in b:continue
    t=b['transform']
    q=t.get('rotation',[0,0,0,1])
    for sec,original in zip(s['sections'],b['sections']):
     rotated=mul(mul(q,original['at']+[0]),[-q[0],-q[1],-q[2],q[3]])
     sec['at']=[round(x+y,7) for x,y in zip(rotated,t['translation'])]
     if 'rotation' in original:sec['rotation']=[round(x,7) for x in mul(q,original['rotation'])]
 elif n=='desktop-monitor':
  e[1].update(x0=.009,y0=-.044,x1=.235,y1=-.008,r1=.035)
 else:
  for l in [f,h]:
   if n=='duct-fan':profile=[(-.06,.02),(-.058,.061),(-.054,.073),(-.043,.08)]
   else:profile=[(-.134,.05),(-.131,.075),(-.12,.087),(-.113,.092)]
   s={k:e[3][k] for k in ['bone','tone','role','swatch','filled','penMm']}
   s.update(id='rotor-sweep',z=1.5,kind='loft',sections=[dict(at=[0,0,z],rx=x,ry=x,rotation=[0,0,0,1]) for z,x in profile])
   l.append(s)
 save()

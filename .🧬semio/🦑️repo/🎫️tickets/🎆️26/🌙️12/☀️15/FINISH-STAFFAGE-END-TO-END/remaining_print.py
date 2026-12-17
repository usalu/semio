exec(open(__file__.replace('remaining_print.py','remaining.py')).read().split("for n in sys.argv")[0])
for n in sys.argv[1:]:
 p,a=get(n)
 old=json.loads(p.read_text())
 doc=copy.deepcopy(old)
 a=doc['asset']
 patches=[]
 g=a['representations']['200' if n=='used-microwave-oven' else '500']['geometry']
 e,f,h=g.values()
 for l in g.values():
  for s in l:
   if s['id'] in ['sill','head','glass','valve-head','control-box','blast-tube']:s.update(penMm=.2)
 if n=='panel-radiator':
  e[1].update(points=[[0,.005],[0,-.035],[.56,-.035],[.56,-.065],[0,-.065],[0,-.105],[.585,-.105],[.585,-.1015],[.6,-.1015],[.6,.0015],[.585,.0015],[.585,.005],[.494,.005],[.494,.04],[.025,.04],[.025,.005]],penMm=.2)
  h[1]['bone']='radiator'
  f[3]['bone']='radiator'
 save()

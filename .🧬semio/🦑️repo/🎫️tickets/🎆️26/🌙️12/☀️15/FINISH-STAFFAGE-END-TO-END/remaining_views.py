exec(open(__file__.replace('remaining_views.py','remaining.py')).read().split("for n in sys.argv")[0])
for n in sys.argv[1:]:
 p,a=get(n)
 old=json.loads(p.read_text())
 doc=copy.deepcopy(old)
 a=doc['asset']
 patches=[]
 V=a['volumes']['500']['body']
 g=a['representations']['500']['geometry']
 e,f,h=g.values()
 if n=='kneeling-gardener':
  for l,x,w in [(e,-.56,.76),(f,-.2,.4)]:
   l[0].update(filled=True,closed=True,points=[[x,-.0175],[round(x+w,4),-.0175],[round(x+w,4),.0575],[x,.0575]],penMm=.2)
 if n=='herring-gull':
  for side,letter,sign,z in [('near','n',-1,53),('far','f',1,12)]:
   for num,length,width in [(1,.204,.0375),(4,.185,.04),(7,.17,.0395),(10,.148,.0375),(12,.127,.0375)]:
    sections=[dict(at=[round(length*portion,5),y,sign*depth],rx=rx,ry=ry,rotation=[0,.70710678,0,.70710678]) for portion,y,depth,rx,ry in [(0,0,0,.0012,.002),(.25,-.002,.0018,.001,.028),(.67,-.003,.0022,.0007,width),(1,0,0,.0004,.002)]]
    e.append(dict(id=side+'-secondary-'+str(num),bone='s'+str(num)+'-'+letter,role='body',z=z-num/10,filled=True,tone=.6,region='wing-plumage',kind='loft',sections=sections))
 if n=='red-squirrel':
  for s in h:
   if s['id'].startswith('tail-'):
    i=int(s['id'][-1])
    for b,x in zip(s['sections'],[[.001,.005,.014,.006],[.002,.0146,.023,.007],[.003,.0236,.0265,.0085],[.003,.0265,.026,.008],[.003,.025,.02,.006],[.003,.0189,.0135,.001]][i-1]):b['rx']=x
 if n=='glass-balustrade':
  e[0]['points']=[[0,-.15],[0,.15],[.015,.15],[.015,.036],[.125,.036],[.125,-.036],[.015,-.036],[.015,-.15]]
  e[1].update(filled=True,closed=True,points=[[.05,-.01075],[.983,-.01075],[.983,.01075],[.05,.01075]],penMm=.2)
  e[2].update(cx=1.004,rx=.0215,ry=.0215,penMm=.2)
 if n=='panel-radiator':
  e[1]['points']=[[0,.005],[0,-.105],[.6,-.105],[.6,.005],[.494,.005],[.494,.04],[.025,.04],[.025,.005]]
  e[3]['penMm']=.2
  for b in h[0]['points']:b[0]={.0335:.03,.1365:.14,0:-.005}[b[0]]
 if n=='tilt-window':e[1]['penMm']=e[2]['penMm']=.2
 if n.endswith('burner'):e[2]['penMm']=e[3]['penMm']=.2
 save()

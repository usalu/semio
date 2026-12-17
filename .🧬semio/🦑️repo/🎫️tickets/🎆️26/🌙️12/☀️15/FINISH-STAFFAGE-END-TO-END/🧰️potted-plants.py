import json,re,sys,pathlib,copy
root=pathlib.Path(sys.argv[1])
fig=[(380,122,54),(400,127,54),(390,127,54),(380,122,54),(370,122,52),(360,117,52),(350,112,50),(350,112,50),(340,107,49),(330,107,48),(320,102,47),(310,102,46),(300,97,45),(300,97,44),(290,92,42),(280,92,41),(270,87,40),(260,82,39),(250,82,38),(240,77,36),(220,71,34),(200,61,32)]
monstera=[(520,239),(560,252),(550,247),(520,229),(480,211),(440,189),(380,162),(320,136),(240,98)]
def violin(l,w,p):
 return [(-p,7),(.02*l,7),(.04*l,.725*w),(.38*l,.725*w),(.76*l,w),(.93*l,.706*w)]
def heart(l,w):
 return [(0,0),(-.107*l,.477*w),(-.007*l,.834*w),(.20*l,w),(.425*l,.956*w),(.641*l,.776*w),(.841*l,.457*w),(.988*l,.044*w)]
def tr(en,de):return dict(en=en,de=de)
def write(p,update):
 t=p.read_text()
 old=json.loads(t)
 obj=next(old[k]for k in ['asset','rendition']if k in old)
 for m in reversed(list(re.finditer(r'"500"\s*:\s*(?=\{)',t))):
  i=m.end()
  d,end=json.JSONDecoder().raw_decode(t,i)
  if update(d,obj):
   key='volumes' if 'body' in d else 'representations'
   assert obj[key]['500']==json.loads(t[i:end])
   obj[key]['500']=d
   s=json.dumps(d,ensure_ascii=False,indent=2).replace('\n','\n      ')
   t=t[:i]+s+t[end:]
 assert json.loads(t)==old
 p.write_text(t)
def drawing(d,a):
 if 'geometry' not in d:return False
 ficus=a['id']=='fiddle-leaf-fig'
 for view,g in d['geometry'].items():
  pot=next(x for x in g if x['id']=='pot')
  if view!='plan':
   pot['points']=[[0,0],[0,.16],[.077,.18],[.077,.129],[.294,.162],[.294,0]] if ficus else [[0,0],[0,.19],[.077,.198],[.077,.152],[.311,.18],[.311,0]]
  g[:]=copy.deepcopy(a['representations']['200']['geometry'][view])
  for i,s in enumerate(g):
   if s['id']=='pot':
    g[i]=dict(pot,z=s['z'])
   elif s['id'].startswith('blade-'):
    n=int(s['id'][-2:])-1
    dims=(fig if ficus else monstera)[n]
    edge=(violin if ficus else heart)(*dims)
    s['points']=[[round(x/1000,5),round(y/1000,5)] for x,y in [(x,-y) for x,y in edge]+[(dims[0],0)]+edge[::-1]]
    if not ficus:s['points'].pop()
    s.pop('penMm',None)
   else:s['penMm']=.1
 d['decisions'].update(silhouette=tr('Twenty-two violin-shaped leaves spiral around three lengths of tapering trunk above a terracotta pot.' if ficus else 'Nine heart-shaped leaves rise on long stalks around a moss pole above the glazed pot.','Zweiundzwanzig geigenförmige Blätter winden sich um drei schmaler werdende Stammabschnitte über einem Terrakottatopf.' if ficus else 'Neun herzförmige Blätter erheben sich an langen Stielen um den Moosstab über dem glasierten Topf.'),retained=tr('Each blade retains its own joint, tilt, tip and tone in all views.','Jede Spreite behält in allen Ansichten ihr Gelenk, ihre Neigung, Spitze und Tönung.'),merged=tr('Pot, saucer and soil form one stepped outline.','Topf, Untersetzer und Erde bilden einen gestuften Umriss.'),omitted=tr('Veins, edge ripples, surface markings and rim highlights disappear.','Adern, Randwellen, Oberflächenzeichnung und Randlichter entfallen.'),thinElements=tr('The axes read as 0.1 mm strokes between filled leaves.','Die Achsen erscheinen als 0,1-mm-Striche zwischen gefüllten Blättern.'),styles=tr('The 0.15 mm contour unites overlapping leaves. Tone separates their layers.','Die 0,15-mm-Kontur verbindet überlappende Blätter. Tonwerte trennen die Schichten.'),overlays=tr('Each blade retains its leaf region. The pot combines wall, soil and saucer.','Jede Spreite behält ihre Blattregion. Der Topf vereint Wand, Erde und Untersetzer.'))
 return True
def manga(d,a):
 for s in d.get('body',[]) + sum(d.get('geometry',{}).values(),[]):
  if s['id'].startswith('petiole-'):s['role']='body'
 return True
for name in ['potted-monstera','fiddle-leaf-fig']: write(root/name/'🔣️.json',drawing)
write(root/'potted-monstera/🎭️styles/manga/🔣️.json',manga)

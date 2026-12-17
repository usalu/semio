import json,re,sys,pathlib
def tr(en,de):return dict(en=en,de=de)
root=pathlib.Path(sys.argv[1])
def edit(name,fn):
 p=root/name/'🔣️.json'
 t=p.read_text()
 old=json.loads(t)['asset']
 for m in reversed(list(re.finditer(r'"500"\s*:\s*(?=\{)',t))):
  i=m.end()
  d,end=json.JSONDecoder().raw_decode(t,i)
  if fn(d):
   key='volumes' if 'body' in d else 'representations'
   assert old[key]['500']==json.loads(t[i:end])
   old[key]['500']=d
   indent=t[t.rfind('\n',0,i)+1:i]
   pad=' '*(len(indent)-len(indent.lstrip()))
   s=json.dumps(d,ensure_ascii=False,indent=2).replace('\n','\n'+pad)
   t=t[:i]+s+t[end:]
 assert json.loads(t)['asset']==old
 p.write_text(t)
def hosta(d):
 mod=json.load(open(sys.argv[2]))
 if 'body' in d:
  assert d['body'][0]==mod['v']['body'][0]
  d.update(mod['v'])
  d['decisions'][0]=tr('The 25 moving blades are six-section lenses with a raised arch. Slender stalks lead to four conical shoot necks.','Die 25 beweglichen Spreiten sind Linsen mit sechs Querschnitten und erhöhtem Bogen. Schlanke Blattstiele führen zu vier kegelförmigen Triebhälsen.')
  d['decisions'][2]=tr('The shoot necks and stalks serve as members. Slender three-section ribs carry the blades above the 76 mm rhizome and root mass.','Triebhälse und Stiele dienen als Stäbe. Schlanke Rippen mit drei Querschnitten tragen die Blätter über dem 76 mm hohen Rhizom und der Wurzelmasse.')
 else:
  d['geometry']=mod['r']['geometry']
  d['decisions'].update(silhouette=tr('The two tiers form a rosette about 2 mm wide in summer. The low leaves spread around an upright heart.','Die zwei Etagen bilden im Sommer eine etwa 2 mm breite Rosette. Die flachen Blätter umgeben ein aufrechtes Herz.'),retained=tr('Each of the 25 blades and its stalk follows its own joint in all three views.','Jede der 25 Spreiten und ihr Stiel folgen in allen drei Ansichten ihrem eigenen Gelenk.'),merged=tr('A single arched lens combines both lobes and the midrib of each leaf.','Eine gewölbte Linse vereint beide Lappen und die Mittelrippe jedes Blattes.'),omitted=tr('Veins, ripples and margin markings are omitted.','Adern, Wellen und Randzeichnung entfallen.'),thinElements=tr('The stalks read as short bands of tone in gaps below the blades.','Die Stiele erscheinen als kurze Tonbänder in den Lücken unter den Spreiten.'),styles=tr('A 0.15 mm contour unites the outer leaves in print. The lighter inner leaves stand above them.','Eine 0,15-mm-Kontur verbindet die äußeren Blätter im Druck. Die helleren inneren Blätter stehen darüber.'))
 return True
def snake(d):
 if 'geometry' not in d:return False
 for view in ['front','elevation']:
  g=d['geometry'][view]
  pot=g[-1]
  assert pot['id']=='pot'
  A,B,C,D,E,F,G,H=pot['points']
  pot.update(points=[D,E,F,G],regions=['pot-wall','soil-surface'])
  g.append(dict(id='saucer',bone='pot',role='body',filled=True,tone=0.3,region='saucer',material='glazed-stoneware',z=3.1,kind='poly',closed=True,points=[A,B,C,H]))
 d['decisions'].update(silhouette=tr('A crown of pointed swords rises above the tapered pot and shallow saucer. In plan a star of leaves covers the pot.','Eine Krone spitzer Schwerter erhebt sich über dem konischen Topf und dem flachen Untersetzer. Im Grundriss bedeckt ein Blattstern den Topf.'),merged=tr('Seven fans form one crown. The saucer joins the pot in plan.','Sieben Fächer bilden eine Krone. Im Grundriss verschmilzt der Untersetzer mit dem Topf.'),overlays=tr('The wall and soil share the pot shape. The saucer has its own outline in both elevations.','Wand und Erde teilen die Topfform. Der Untersetzer hat in beiden Ansichten einen eigenen Umriss.'))
 return True
edit('snake-plant',snake)
edit('hosta-clump',hosta)

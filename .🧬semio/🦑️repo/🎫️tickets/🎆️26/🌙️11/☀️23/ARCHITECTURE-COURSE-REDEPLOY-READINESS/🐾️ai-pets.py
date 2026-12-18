import json,copy,os
R='/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🐾️pets/'
base=json.load(open(R+'📊️bar-chart/🔣️.json'))
E_=[0.4,0,0.6,1]
def track(bone,ch,vals):
    n=len(vals)-1
    return {"bone":bone,"channel":ch,"keys":[{"at":i/n if i<n else 1,"value":v,**({"ease":E_} if i<n else {})} for i,v in enumerate(vals)]}
def part(i,b,shape,fill,stroke,w=1):
    return {"id":i,"bone":b,"shape":shape,"fill":fill,"stroke":stroke,**({"strokeWidth":w} if w else {})}
def path(d): return {"kind":"path","d":d}
def line(a,b,c,d): return {"kind":"line","x1":a,"y1":b,"x2":c,"y2":d}
def rect(x,y,w,h,r=1): return {"kind":"rect","x":x,"y":y,"width":w,"height":h,"radius":r}
def ell(x,y,rx,ry): return {"kind":"ellipse","cx":x,"cy":y,"rx":rx,"ry":ry}
S=[
dict(id="robot",dir="🤖️robot",en="Robby, the robot",de="Robby, der Roboter",ten="robot",tde="Roboter",
 size=(52,54),pal=("#8fa3b8","#6fd3c6","#e4ebf2"),conc=(0,-23),
 sil="M -18 -18 L 18 -18 Q 22 -18 22 -14 L 22 19 L -22 19 L -22 -14 Q -22 -18 -18 -18 Z",
 det=[part("d0","b",line(0,-18,0,-23),"none","ink"),part("d1","b",rect(-12,5,24,10,2),"detail","ink"),part("d2","b",line(-7,10,7,10),"none","ink"),part("d3","b",line(-26,-2,-22,-2),"none","ink")],
 con=part("concept","concept",ell(0,0,3,3),"accent","accent",0),
 clip=[track("concept","scaleX",[0.6,1.7,0.6]),track("concept","scaleY",[0.6,1.7,0.6]),track("b","rotation",[0,-3,3,0])],
 trick=("Explore robot","Roboter erkunden"),
 canopy="M -30 0 Q -30 -26 0 -26 Q 30 -26 30 0 Z M 0 -26 V -34 M -3 -34 H 3 M -15 0 V -20 M 15 0 V -20 M -8 -12 H 8",
 motif=("Robot antenna dome with panel seams","Roboterantennenkuppel mit Plattenfugen")),
dict(id="prompt",dir="💬️prompt",en="Prompty, the prompt",de="Prompty, der Prompt",ten="prompt",tde="Prompt",
 size=(60,58),pal=("#b9a5d6","#f08fa5","#f1ecf8"),conc=(14,12),
 sil="M -24 -18 L 22 -18 Q 27 -18 27 -13 L 27 14 Q 27 19 22 19 L -4 19 L -16 27 L -14 19 L -19 19 Q -24 19 -24 14 Z",
 det=[part("d0","b",line(-18,4,2,4),"none","ink"),part("d1","b",line(-18,10,-4,10),"none","ink"),part("d2","b",line(-19,-14,-14,-14),"none","ink"),part("d3","b",line(18,-14,23,-14),"none","ink")],
 con=part("concept","concept",rect(-1.5,-5,3,10,0.5),"accent","accent",0),
 clip=[track("concept","scaleY",[1,0.15,1,0.15,1]),track("b","rotation",[0,-3,3,0])],
 trick=("Explore prompt","Prompt erkunden"),
 canopy="M -30 0 Q -30 -28 0 -28 Q 30 -28 30 0 Z M -14 -10 H 14 M -14 -17 H 5 M 8 -17 V -13",
 motif=("Speech-bubble dome with text lines and caret","Sprechblasenkuppel mit Textzeilen und Schreibmarke")),
dict(id="neural-network",dir="🧠️neural-network",en="Neuri, the neural network",de="Neuri, das neuronale Netz",ten="neural network",tde="neuronales Netz",
 size=(54,54),pal=("#e8a2c0","#7fd1ae","#f6e2ea"),conc=(-17,11),
 sil="M -14 -18 L 14 -18 L 27 -6 L 27 8 L 14 19 L -14 19 L -24 8 L -24 -6 Z",
 det=[part("d0","b",line(-17,11,18,11),"none","ink"),part("d1","b",ell(-17,11,3,3),"detail","ink"),part("d2","b",ell(1,11,3,3),"detail","ink"),part("d3","b",ell(18,11,3,3),"detail","ink")],
 con=part("concept","concept",ell(0,0,2.6,2.6),"accent","accent",0),
 clip=[track("concept","x",[0,18,35,18,0]),track("concept","scaleX",[1,1.5,1,1.5,1]),track("concept","scaleY",[1,1.5,1,1.5,1]),track("b","rotation",[0,-3,3,0])],
 trick=("Explore neural network","Neuronales Netz erkunden"),
 canopy="M -30 0 L -15 -26 L 0 -10 L 15 -26 L 30 0 Z M -15 -26 L 15 -26 M 0 -10 V 0 M -15 -26 V 0 M 15 -26 V 0",
 motif=("Layered network graph of nodes and links","Geschichteter Netzgraph aus Knoten und Verbindungen")),
dict(id="token",dir="🔤️token",en="Toki, the token",de="Toki, das Token",ten="token",tde="Token",
 size=(54,52),pal=("#d9b46a","#5db7e0","#f4ead2"),conc=(12,10),
 sil="M -22 -18 H 12 L 27 -3 V 19 H -22 Z",
 det=[part("d0","b",path("M 12 -18 V -3 H 27"),"none","ink"),part("d1","b",line(-17,6,2,6),"none","ink"),part("d2","b",line(-17,13,-3,13),"none","ink"),part("d3","b",line(-17,-14,-8,-14),"none","ink")],
 con=part("concept","concept",rect(-6,-3,12,6,1.5),"accent","accent",0),
 clip=[track("concept","x",[0,4,0]),track("concept","scaleX",[1,0.55,1]),track("b","rotation",[0,-3,3,0])],
 trick=("Explore token","Token erkunden"),
 canopy="M -30 0 V -22 H 14 L 30 -6 V 0 Z M 14 -22 V -6 H 30 M -22 -14 H 2 M -22 -8 H -6",
 motif=("Text-snippet tile with folded corner","Textschnipselkachel mit umgeknickter Ecke")),
]
canopies=[]
for s in S:
    d=copy.deepcopy(base)
    d['id']=s['id'];d['name']={"en":s['en'],"de":s['de']};d['thing']={"en":s['ten'],"de":s['tde']}
    d['grounds']=["topic/ai"]
    d['size']={"width":s['size'][0],"height":s['size'][1]}
    d['palette']=dict(zip(("body","accent","detail"),s['pal']))
    for b in d['bones']:
        if b['id']=='concept': b['parent']='b';b['x'],b['y']=s['conc']
    keep=[p for p in d['parts'] if p['id'] in('l','q','a','z')]
    sil=part("silhouette","b",path(s['sil']),"body","ink",1.6)
    d['parts']=keep+[sil]+s['det']+[s['con']]
    for c in d['clips']:
        if c['id']=='c': c['tracks']=s['clip']
    for t in d['tricks']:
        if t['id']=='demonstrate': t['name']={"en":s['trick'][0],"de":s['trick'][1]}
    d['canopy']=path(s['canopy'])
    os.makedirs(R+s['dir'],exist_ok=True)
    open(R+s['dir']+'/🔣️.json','w',encoding='utf8').write(json.dumps(d,ensure_ascii=False,indent=2)+"\n")
    canopies.append({"id":s['id'],"motif":{"en":s['motif'][0],"de":s['motif'][1]},"shape":path(s['canopy']),"rim":[-30,0,30,0]})
json.dump(canopies,open(os.path.dirname(os.path.abspath(__file__))+'/🗑️generated/ai-canopies.json','w'),ensure_ascii=False)

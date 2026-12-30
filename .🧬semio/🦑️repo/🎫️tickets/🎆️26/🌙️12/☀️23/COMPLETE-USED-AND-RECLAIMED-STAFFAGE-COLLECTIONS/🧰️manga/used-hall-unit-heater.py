"""🌬️ A dismantled hall unit heater stands in its black C-shaped yoke on two battens on a Euro pallet: a white square casing with a deep open outlet and black louvres, one hanging, and a dished black wire guard over the fan at the back."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-hall-unit-heater"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["pallet-softwood","bracket-steel","hammer-finish","aluminium-fins","louvre-aluminium","motor-paint","guard-wire","steel-pipe","pe-cap","plate-aluminium","soot","rust"]
NOTES=text("A dismantled hall unit heater stands in its black C-shaped yoke on two battens on a Euro pallet: a white square casing with a deep open outlet and black louvres, one hanging, and a dished black wire guard over the fan at the back.","Ein ausgebauter Hallenlufterhitzer steht in seiner schwarzen C-förmigen Konsole auf zwei Kanthölzern auf einer Europalette: weißes quadratisches Gehäuse mit tiefem offenem Auslass und schwarzen Lamellen, eine hängt, und hinten ein gewölbter schwarzer Drahtkorb über dem Ventilator.")
DECISIONS=bilingual_decisions([["White casing frame with a dark far wall around an open outlet: toned coil, two hard cast shadows and six black louvres with white upper faces, the fifth hanging with its lit face to the front; open fan ring at the back with five toned blades, black motor and a wire cone of eight spokes and one hoop; black yoke with toned rust sleeves and four white anchor holes; white stubs with black caps, black terminal box with cut cable, toned type plate, dark soot wedge, two scratches; pallet of white boards and blocks with toned stringers and skids.","Weißer Gehäuserahmen mit dunkler abgewandter Wand um einen offenen Auslass: getöntes Register, zwei harte Schlagschatten und sechs schwarze Lamellen mit weißen Oberseiten, die fünfte hängt und zeigt vorn ihre helle Seite; hinten offener Ventilatorring mit fünf getönten Schaufeln, schwarzem Motor und Drahtkegel aus acht Speichen und einem Reif; schwarze Konsole mit getönten Rostmanschetten und vier weißen Ankerlöchern; weiße Stutzen mit schwarzen Kappen, schwarzer Klemmkasten mit gekapptem Kabel, getöntes Typenschild, dunkler Rußkeil, zwei Kratzer; Palette aus weißen Brettern und Klötzen mit getönten Riegeln und Kufen."],["Casing frame, toned coil with cast shadows, six black louvres, the fifth hanging; fan ring with five blades, motor and four tapered spokes; black yoke with two rust sleeves; black stubs, terminal box and type plate, soot wedge; pallet with white boards, black stringers and skids, toned blocks.","Gehäuserahmen, getöntes Register mit Schlagschatten, sechs schwarze Lamellen, die fünfte hängt; Ventilatorring mit fünf Schaufeln, Motor und vier spitz zulaufenden Speichen; schwarze Konsole mit zwei Rostmanschetten; schwarze Stutzen, Klemmkasten und Typenschild, Rußkeil; Palette mit weißen Brettern, schwarzen Riegeln und Kufen, getönten Klötzen."],["White casing open at the front with black floor and dark-toned far wall, the light-toned coil plane and three black louvres, the upper one hanging; the guard as a black cone; the yoke as one black C; black stubs and terminal box; white deck on three black feet.","Vorn offenes weißes Gehäuse mit schwarzem Boden und dunkel getönter abgewandter Wand, das hell getönte Register und drei schwarze Lamellen, die obere hängt; der Korb als schwarzer Kegel; die Konsole als ein schwarzes C; schwarze Stutzen und Klemmkasten; weißes Deck auf drei schwarzen Füßen."],["White block with two black louvre bars in a white front frame on a white pallet, black guard cone, black C of the yoke, black battens.","Weißer Block mit zwei schwarzen Lamellenbalken in weißem Frontrahmen auf weißer Palette, schwarzer Korbkegel, schwarzes C der Konsole, schwarze Kanthölzer."]],["True casing, pallet, yoke section and overall height; louvres 10, 20 and 40 mm thick at 1:50, 1:100 and 1:200; at 1:500 two bars of 110 mm stand for six louvres.","Wahres Gehäuse, Palette, Konsolenprofil und Gesamthöhe; Lamellen 10, 20 und 40 mm stark in 1:50, 1:100 und 1:200; in 1:500 stehen zwei Balken von 110 mm für sechs Lamellen."],["Hammer-finish texture, screws, coil fins and headers, two of three guard hoops; the cable from 1:100, the rust and soot from 1:200.","Hammerschlagstruktur, Schrauben, Registerlamellen und Sammler, zwei von drei Korbreifen; das Kabel ab 1:100, Rost und Ruß ab 1:200."])
VOLUME_DECISIONS=DECISIONS
RISE=(279,369,459,549,639,729)
YOKE=[(-395,144),(178,144),(178,184),(-347,184),(-347,824),(178,824),(178,864),(-395,864)]
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body"):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right: the smallest z lies on top."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1),reach(0,1),reach(1,1)),material=material,role=role)
def stroke(k,id,bone,ink,material,ends,side=1,role="texture"):
    """🖌️ As the library stroke, with the same true depth for the side elevation."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=material,role=role)
def slab(k,id,bone,ink,slot,x,y,z,role="body"):
    """🧱️ One sharp box from its three spans in millimetres, with its rectangle in every view."""
    (x0,x1),(y0,y1),(z0,z1)=[(v[0]/1000,v[1]/1000) for v in (x,y,z)]
    y0,y1=y0+k.lift[1],y1+k.lift[1]
    k.box(id,bone,SWATCH[ink],((x0+x1)/2,(y0+y1)/2,(z0+z1)/2),(x1-x0,y1-y0,z1-z0),material=M[slot],role=role)
    k.el(id,bone,P([(x0,y0),(x1,y0),(x1,y1),(x0,y1)]),SWATCH[ink],role=role,z=-z0)
    k.fr(id,bone,P([(z0,y0),(z1,y0),(z1,y1),(z0,y1)]),SWATCH[ink],role=role,z=x1)
    k.pl(id,bone,P([(x0,z0),(x1,z0),(x1,z1),(x0,z1)]),SWATCH[ink],role=role,z=y1)
def mark(k,id,bone,ink,slot,axis,sections):
    """✒️ One flat mark without key line."""
    profile(k,id,bone,ink,axis,M[slot],sections,exp=12,role="texture")
def clockwise(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def disc(radius,count=24):
    return [(504+radius*math.sin(math.tau*i/count),radius*math.cos(math.tau*i/count)) for i in range(count)]
def sheet(k,id,bone,ink,slot,outline,x,hole=None,role="body"):
    """🪟️ A sheet standing across the air stream: outline `(y, z)` in millimetres between two x, one extrusion with its hole in the body."""
    pts=[(y/1000,z/1000) for y,z in outline]
    x0,x1=x[0]/1000,x[1]/1000
    ys,zs=[p[0] for p in pts],[p[1] for p in pts]
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],"front",clockwise(pts),x0,x1,material=M[slot],role=role,**({"holes":[clockwise([(y/1000,z/1000) for y,z in hole])]} if hole else {}))
    k.el(id,bone,P([(x0,min(ys)),(x1,min(ys)),(x1,max(ys)),(x0,max(ys))]),SWATCH[ink],role=role,z=-min(zs))
    k.fr(id,bone,P([(z,y) for y,z in pts]),SWATCH[ink],role=role,z=x1)
    k.pl(id,bone,P([(x0,min(zs)),(x1,min(zs)),(x1,max(zs)),(x0,max(zs))]),SWATCH[ink],role=role,z=max(ys))
def yoke(k):
    """🧲️ The whole yoke as one black C between two z."""
    pts=[(x/1000,y/1000) for x,y in YOKE]
    if k.m:
        k.m.ext("yoke","bracket","black","side",clockwise(pts),-0.02,0.02,material=M[1])
    k.el("yoke","bracket",P(pts),"black",z=0.02)
    k.fr("yoke","bracket",P([(-0.02,0.144),(0.02,0.144),(0.02,0.864),(-0.02,0.864)]),"black",z=0.178)
    k.pl("yoke","bracket",P([(-0.395,-0.02),(0.178,-0.02),(0.178,0.02),(-0.395,0.02)]),"black",z=0.864)
def pallet(k,s):
    top,stringer,block,skid={"50":"WLWL","100":"WKLK"}[s]
    for n,(x,w) in enumerate(((-327.5,145),(-163.75,100),(0,145),(163.75,100),(327.5,145))):
        slab(k,f"top-board-{n+1}","pallet",top,0,(x-w/2,x+w/2),(122,144),(-600,600))
    for n,z in enumerate((-527.5,0,527.5)):
        slab(k,f"stringer-{n+1}","pallet",stringer,0,(-400,400),(100,122),(z-72.5,z+72.5))
        for j,(x,w) in enumerate(((-350,100),(0,145),(350,100))):
            slab(k,f"block-{j+1}-{n+1}","pallet",block,0,(x-w/2,x+w/2),(22,100),(z-72.5,z+72.5))
    for n,(x,w) in enumerate(((-350,100),(0,145),(350,100))):
        slab(k,f"bottom-board-{n+1}","pallet",skid,0,(x-w/2,x+w/2),(0,22),(-600,600))
def battens(k,ink):
    slab(k,"batten-right","pallet",ink,0,(-100,380),(144,194),(-270,-190))
    slab(k,"batten-left","pallet",ink,0,(-100,380),(144,194),(190,270))
def shell(k,far,floor):
    slab(k,"casing-bottom","unit",floor,2,(-37,313),(194,234),(-310,310))
    slab(k,"casing-top","unit","W",2,(-37,313),(774,814),(-310,310))
    slab(k,"casing-right","unit","W",2,(-37,313),(234,774),(-310,-270))
    slab(k,"casing-left","unit",far,2,(-37,313),(234,774),(270,310))
def louvres(k,numbers,thick):
    """🪟️ The blades are drawn as projected bodies, so a turned blade grows taller in the front view and the hanging one is told from its neighbours."""
    for n in numbers:
        y=RISE[n-1]
        k.box(f"louvre-blade-{n}",f"louvre-{n}","black",(.3,y/1000+k.lift[1],0),(.084,thick/1000,.538),material=M[4],role="body")
        k.loft(f"louvre-blade-{n}",f"louvre-{n}","black","z",[(.3,y/1000+k.lift[1],z,.042,thick/2000) for z in (-.269,.269)],e=40,z=(.269,.342,(y+thick/2)/1000),d3=False)
def lit(k):
    """💡️ The white upper face of every blade at 1:50: a level blade hides it from the front, the hanging one turns it into the light."""
    for n,y in enumerate(RISE,1):
        k.box(f"louvre-light-{n}",f"louvre-{n}","white",(.3,(y+5)/1000+k.lift[1],0),(.068,.001,.522),material=M[4],role="texture")
        k.loft(f"louvre-light-{n}",f"louvre-{n}","white","z",[(.3,(y+5)/1000+k.lift[1],z,.034,.0005) for z in (-.261,.261)],e=40,z=(.261,.343,(y+5.5)/1000),d3=False,role="texture")
def fan(k):
    for n,turn in enumerate((90,162,234,306,18)):
        petal=[(504+r*math.sin(math.radians(turn+a)),r*math.cos(math.radians(turn+a))) for r,a in ((62,-24),(222,-8),(228,10),(222,26),(62,24))]
        sheet(k,f"fan-blade-{n+1}","fan","L",5,petal,(-30,-26),role="texture")
    profile(k,"fan-hub","fan","K","x",M[5],"-45,504,0,70,70 -10,504,0,70,70 0,504,0,45,45",exp=2)
def fine(k,s):
    pallet(k,s)
    battens(k,"L")
    shell(k,"D","W")
    sheet(k,"back-panel","unit","W",2,[(234,-270),(234,270),(774,270),(774,-270)],(-37,-27),hole=disc(235))
    sheet(k,"guard-ring","unit","K",6,disc(255),(-47,-37),hole=disc(240))
    slab(k,"coil-back","unit","K",3,(131,133),(234,774),(-270,270),role="texture")
    slab(k,"coil","unit","L",3,(133,203),(234,774),(-270,270))
    slab(k,"shade-top","unit","K",2,(203,206),(729,774),(-270,270),role="texture")
    slab(k,"shade-side","unit","K",2,(203,206),(234,729),(-270,-225),role="texture")
    louvres(k,(1,2,3,4,5,6),10 if s=="50" else 20)
    fan(k)
    profile(k,"fan-motor","unit","K","x",M[5],"-150,504,0,70,70 -45,504,0,70,70",exp=2)
    slab(k,"column-plate","bracket","K",1,(-395,-387),(144,864),(-60,60))
    slab(k,"upright","bracket","K",1,(-387,-347),(144,864),(-20,20))
    slab(k,"arm-lower","bracket","K",1,(-347,178),(144,184),(-20,20))
    slab(k,"arm-upper","bracket","K",1,(-347,178),(824,864),(-20,20))
    slab(k,"rust-arm-upper-end","bracket","L",11,(18,180),(822,866),(-22,22),role="texture")
    slab(k,"rust-upright-foot","bracket","L",11,(-386,-345),(144,304),(-22,22),role="texture")
    slab(k,"terminal-box","unit","K",5,(-17,83),(460,540),(-360,-310))
    mark(k,"soot-side","unit","D",10,"y","291,600,-311,22,1 258,814,-311,55,1")
    slab(k,"soot-top","unit","D",10,(213,313),(814,816),(-310,310),role="texture")
    if s=="50":
        lit(k)
        for n in range(8):
            a,b=math.radians(45*n),math.radians(45*n+45)
            sa,ca,sb,cb=math.sin(a),math.cos(a),math.sin(b),math.cos(b)
            stroke(k,f"guard-spoke-{n+1}","unit","K",M[6],f"-42,{504+247*sa:.1f},{247*ca:.1f},5 -146,{504+72*sa:.1f},{72*ca:.1f},3")
            stroke(k,f"guard-hoop-{n+1}","unit","K",M[6],f"-94,{504+160*sa:.1f},{160*ca:.1f},4 -94,{504+160*sb:.1f},{160*cb:.1f},4")
        profile(k,"pivot-bearing-lower","bracket","K","y",M[1],"138,184,0,30,30 138,194,0,30,30",exp=2)
        profile(k,"pivot-bearing-upper","bracket","K","y",M[1],"138,814,0,30,30 138,824,0,30,30",exp=2)
        slab(k,"rust-upright-head","bracket","L",11,(-386,-345),(744,866),(-22,22),role="texture")
        slab(k,"rust-arm-lower-weld","bracket","L",11,(-347,-227),(144,186),(-22,22),role="texture")
        for n,(y,z) in enumerate(((204,-35),(204,35),(804,-35),(804,35))):
            profile(k,f"anchor-hole-{n+1}","bracket","W","x",M[1],f"-397,{y},{z},7,7 -395,{y},{z},7,7",exp=2,role="texture")
        for name,y in (("return",314),("flow",694)):
            profile(k,f"stub-{name}","unit","W","z",M[7],f"168,{y},-370,17,17 168,{y},-310,17,17",exp=2)
            profile(k,f"cap-{name}","unit","K","z",M[8],f"168,{y},-390,21,21 168,{y},-370,21,21",exp=2)
        profile(k,"cut-cable","unit","K","y",M[8],"33,240,-335,5,5 33,460,-335,5,5",exp=2)
        slab(k,"type-plate","unit","L",9,(-17,83),(630,690),(-312,-310),role="texture")
        stroke(k,"scratch-low","unit","K",M[2],"70,290,-311,4 130,376,-311,0")
        stroke(k,"scratch-high","unit","K",M[2],"104,282,-311,4 152,351,-311,0")
    else:
        for n,(sa,ca) in enumerate(((0,1),(1,0),(0,-1),(-1,0))):
            stroke(k,f"guard-spoke-{n+1}","unit","K",M[6],f"-42,{504+245*sa},{245*ca},10 -146,{504+72*sa},{72*ca},4")
        for name,y in (("return",314),("flow",694)):
            profile(k,f"stub-{name}","unit","K","z",M[7],f"168,{y},-390,21,21 168,{y},-310,21,21",exp=2)
        slab(k,"type-plate","unit","K",9,(-17,83),(630,690),(-313,-310),role="texture")
def coarse(k):
    slab(k,"deck","pallet","W",0,(-400,400),(100,144),(-600,600))
    for n,(x0,x1) in enumerate(((-400,-300),(-72,72),(300,400))):
        slab(k,f"foot-{n+1}","pallet","K",0,(x0,x1),(0,100),(-600,600))
    battens(k,"K")
    shell(k,"D","K")
    slab(k,"back-panel","unit","W",2,(-37,-17),(234,774),(-270,270))
    slab(k,"coil","unit","L",3,(133,203),(234,774),(-270,270))
    louvres(k,(1,3,5),40)
    profile(k,"guard","unit","K","x",M[6],"-150,504,0,70,70 -37,504,0,250,250",exp=2)
    yoke(k)
    for name,y in (("return",314),("flow",694)):
        profile(k,f"stub-{name}","unit","K","z",M[7],f"168,{y},-390,21,21 168,{y},-310,21,21",exp=2)
    slab(k,"terminal-box","unit","K",5,(-17,83),(460,540),(-360,-310))
def sign(k):
    slab(k,"pallet","pallet","W",0,(-400,400),(0,144),(-600,600))
    battens(k,"K")
    slab(k,"casing","unit","W",2,(-37,313),(194,814),(-310,310))
    slab(k,"outlet-lower","unit","K",4,(213,343),(322,432),(-200,200),role="texture")
    slab(k,"outlet-upper","unit","K",4,(213,343),(576,686),(-200,200),role="texture")
    profile(k,"guard","unit","K","x",M[6],"-150,504,0,75,75 -37,504,0,250,250",exp=2)
    yoke(k)
def figure(k,s):
    if s in ("50","100"):
        fine(k,s)
    elif s=="200":
        coarse(k)
    else:
        sign(k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)

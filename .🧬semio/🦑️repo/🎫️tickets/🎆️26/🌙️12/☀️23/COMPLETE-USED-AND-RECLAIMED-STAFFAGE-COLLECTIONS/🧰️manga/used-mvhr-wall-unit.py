"""🫁 A dismantled heat recovery unit stands with its front open on two bearers on a Euro pallet: a toned foam body with a white hexagonal exchanger and two black fan covers, four sawn duct stubs on top, the grey filter pulled out, the front cover leaning behind."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-mvhr-wall-unit"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["pallet-pine","spruce","painted-steel-aged","epp-foam","ps-plate","filter-media-dusty","pp-black","pp-white","pe-hose","galv-duct","galv","epdm","display-glass","paper-label"]
NOTES=text("A dismantled heat recovery unit stands with its front open on two bearers on a Euro pallet: a toned foam body with a white hexagonal exchanger and two black fan covers, four sawn duct stubs on top, the grey filter pulled out, the front cover leaning behind.","Ein ausgebautes Wohnraumlüftungsgerät steht mit offener Front auf zwei Kanthölzern auf einer Europalette: getönter Schaumkörper mit weißem sechseckigem Wärmeübertrager und zwei schwarzen Ventilatordeckeln, oben vier abgesägte Rohrstutzen, der graue Filter herausgezogen, die Frontabdeckung dahinter angelehnt.")
DECISIONS=bilingual_decisions([["White casing with a toned far side around the dark foam body, two hard cast shadows under the fascia; white hexagon with a toned facet, three plate lines and its own cast shadow; black fan covers with a glint; open duct stubs of four lengths in black collars; dusty filter with four black pleats and a black cap; the cover as a shallow tray with a toned lining; rail, spacers, trap and cut hose; type plate over its label ghost, scratch, scuff, limescale run, dust edge and pallet stamp.","Weißes Gehäuse mit getönter abgewandter Seite um den dunklen Schaumkörper, zwei harte Schlagschatten unter der Blende; weißes Sechseck mit getönter Facette, drei Plattenlinien und eigenem Schlagschatten; schwarze Ventilatordeckel mit Glanzstrich; offene Rohrstutzen in vier Längen in schwarzen Manschetten; staubiger Filter mit vier schwarzen Falten und schwarzer Kappe; die Abdeckung als flache Wanne mit getönter Auskleidung; Schiene, Abstandhalter, Siphon und gekappter Schlauch; Typenschild über seinem Etikettschatten, Kratzer, Schramme, Kalkspur, Staubkante und Palettenstempel."],["Casing walls around the dark foam body, one cast shadow under the fascia, white hexagon on its cast shadow, two black fan covers; duct stubs of four lengths on black collars; dusty filter with a black cap; the cover with black edges and a toned lining; one scratch.","Gehäusewände um den dunklen Schaumkörper, ein Schlagschatten unter der Blende, weißes Sechseck auf seinem Schlagschatten, zwei schwarze Ventilatordeckel; Rohrstutzen in vier Längen auf schwarzen Manschetten; staubiger Filter mit schwarzer Kappe; die Abdeckung mit schwarzen Kanten und getönter Auskleidung; ein Kratzer."],["White casing with one toned far side and a recessed black front that carries the white hexagon; four open stubs, black filter bar, white cover with black edges; white deck on black runners.","Weißes Gehäuse mit einer getönten abgewandten Seite und zurückgesetzter schwarzer Front mit dem weißen Sechseck; vier offene Stutzen, schwarzer Filterbalken, weiße Abdeckung mit schwarzen Kanten; weißes Deck auf schwarzen Kufen."],["White block with a black front and a white hexagon, four black stubs, black filter bar and black leaning cover with a white face on a white pallet.","Weißer Block mit schwarzer Front und weißem Sechseck, vier schwarze Stutzen, schwarzer Filterbalken und schwarze angelehnte Abdeckung mit weißer Fläche auf weißer Palette."]],["True casing, pallet, cover lean and overall height; stubs of one length at 1:500 and a cover 75 mm thick there.","Wahres Gehäuse, wahre Palette, Neigung der Abdeckung und Gesamthöhe; bei 1:500 Stutzen einer Länge und eine 75 mm starke Abdeckung."],["Spiral seams, nail rows, air channels in the foam and hems; the trap, the spacers and the fan covers from 1:200, all marks from 1:200, the rail at 1:500.","Falznähte der Rohre, Nagelreihen, Luftkanäle im Schaum und Falze; Siphon, Abstandhalter und Ventilatordeckel ab 1:200, alle Spuren ab 1:200, die Schiene bei 1:500."])
VOLUME_DECISIONS=DECISIONS
STUBS=(("outdoor",-145,-190,1214),("exhaust",-145,190,1264),("supply",115,-190,1194),("extract",115,190,1234))
HEXAGON=[(350,0),(455,-170),(665,-170),(770,0),(665,170),(455,170)]
INSIDE=("exchanger","shade-","fan-cover","foam-body","open-front","limescale","cover-face")
def seen(id,near):
    """🙈️ The parts of the open front stand under the casing top and the outer face of the cover under its lining: the plan leaves them out."""
    return (*near[:2],None) if id.startswith(INSIDE) else near
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body"):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right: the smallest z lies on top."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=seen(id,(reach(2,-1),reach(0,1),reach(1,1))),material=material,role=role)
def stroke(k,id,bone,ink,slot,ends):
    """🖌️ A tapered pen stroke with the true depth for the side elevation."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=seen(id,(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t))),material=M[slot],role="texture")
def brick(k,id,bone,ink,x,y,z,near,role):
    """📐️ The drawing of a box, in metres, as a two-section loft along its longest side, so that every pose ranks it by its true nearest face; a view without a depth stays empty."""
    spans=(x,y,z)
    axis=max(range(3),key=lambda i:spans[i][1]-spans[i][0])
    a,b=[i for i in range(3) if i!=axis]
    rows=[]
    for end in spans[axis]:
        at=[(v[0]+v[1])/2 for v in spans]
        at[axis]=end
        rows.append((*at,(spans[a][1]-spans[a][0])/2,(spans[b][1]-spans[b][0])/2))
    k.loft(id,bone,SWATCH[ink],"xyz"[axis],rows,e=40,z=seen(id,near),role=role,d3=False)
def slab(k,id,bone,ink,slot,x,y,z,role="body",front=None):
    """🧱️ One sharp box from its three spans in millimetres, with its rectangle in every view; `front` types its depth in the front view, for the fittings on the back that must stay under the cover when it closes the casing."""
    (x0,x1),(y0,y1),(z0,z1)=[(v[0]/1000,v[1]/1000) for v in (x,y,z)]
    y0,y1=y0+k.lift[1],y1+k.lift[1]
    k.box(id,bone,SWATCH[ink],((x0+x1)/2,(y0+y1)/2,(z0+z1)/2),(x1-x0,y1-y0,z1-z0),material=M[slot],role=role)
    brick(k,id,bone,ink,(x0,x1),(y0,y1),(z0,z1),(-z0,x1 if front is None else front,y1),role)
def clockwise(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def sheet(k,id,bone,ink,slot,outline,x,holes=(),role="body"):
    """🪟️ A sheet facing ahead: outline `(y, z)` in millimetres between two x, one extrusion with its holes in the body; the front view ranks it by its middle, as the engine does."""
    pts=[(y/1000,z/1000) for y,z in outline]
    x0,x1=x[0]/1000,x[1]/1000
    ys,zs=[p[0] for p in pts],[p[1] for p in pts]
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],"front",clockwise(pts),x0,x1,material=M[slot],role=role,**({"holes":[clockwise([(y/1000,z/1000) for y,z in hole]) for hole in holes]} if holes else {}))
    k.fr(id,bone,P([(z,y) for y,z in pts]),SWATCH[ink],role=role,z=(x0+x1)/2)
    brick(k,id,bone,ink,(x0,x1),(min(ys),max(ys)),(min(zs),max(zs)),(-min(zs),None,max(ys)),role)
def flank(k,id,bone,ink,slot,outline,z,role="body",front=None):
    """🧷️ A plate facing sideways: outline `(x, y)` in millimetres between two z."""
    pts=[(x/1000,y/1000) for x,y in outline]
    z0,z1=z[0]/1000,z[1]/1000
    xs,ys=[p[0] for p in pts],[p[1] for p in pts]
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],"side",clockwise(pts),z0,z1,material=M[slot],role=role)
    k.el(id,bone,P(pts),SWATCH[ink],role=role,z=-z0)
    brick(k,id,bone,ink,(min(xs),max(xs)),(min(ys),max(ys)),(z0,z1),(None,max(xs) if front is None else front,max(ys)),role)
def pipe(k,id,ink,slot,x,z,y,radius,bore,role="body"):
    """🕳️ An open pipe standing on the casing: two heights, outer radius and bore in millimetres; the drawing shows the bore as a black disc in plan."""
    cx,cz,y0,y1,r,b=x/1000,z/1000,y[0]/1000,y[1]/1000,radius/1000,bore/1000
    if k.m:
        k.m.rev(id,"unit",SWATCH[ink],(cx,0,cz),(0,1,0),[(y0,b),(y0,r),(y1,r),(y1,b),(y0,b)],material=M[slot],role=role)
    k.loft(id,"unit",SWATCH[ink],"y",[(cx,y0,cz,r,r),(cx,y1,cz,r,r)],e=2,z=(r-cz,cx+r,y1),role=role,d3=False)
def bore(k,id,ink,x,z,y,radius):
    """🕳️ The dark inside of a pipe: a thin skin down to the casing, one disc in plan."""
    cx,cz,y0,y1,r=x/1000,z/1000,y[0]/1000,y[1]/1000,radius/1000
    if k.m:
        k.m.rev(id,"unit",SWATCH[ink],(cx,0,cz),(0,1,0),[(y0,0),(y0,r),(y1,r),(y1,r-0.003),(y0+0.004,r-0.003),(y0+0.004,0),(y0,0)],material=M[9],role="texture")
    k.loft(id,"unit",SWATCH[ink],"y",[(cx,y0,cz,r,r),(cx,y1,cz,r,r)],e=2,z=(None,None,y1+0.017),role="texture",d3=False)
def leaf(k,id,ink,slot,u,v,w,role="body"):
    """🚪️ One plate of the leaning cover in the frame of its bone: up the cover, backwards through it, sideways; its outer face (v 0) lies on top in front, its inside in plan."""
    (u0,u1),(v0,v1),(w0,w1)=[(a[0]/1000,a[1]/1000) for a in (u,v,w)]
    k.limb(id,"cover",SWATCH[ink],[(u0,(v0+v1)/2,(w0+w1)/2,(v1-v0)/2,(w1-w0)/2),(u1,(v0+v1)/2,(w0+w1)/2,(v1-v0)/2,(w1-w0)/2)],e=40,z=seen(id,(-w0,-0.28-v0,0.8355+v1/10 if u1>0.1 else 0.164)),material=M[slot],role=role)
def pallet(k,s):
    deck,stringer,block,skid={"50":"WLWL","100":"WKLK"}[s]
    for n,(z0,z1) in enumerate(((-400,-255),(-213.75,-113.75),(-72.5,72.5),(113.75,213.75),(255,400))):
        slab(k,f"deck-board-{n+1}","pallet",deck,0,(-600,600),(122,144),(z0,z1))
    for n,(x0,x1) in enumerate(((-600,-455),(-72.5,72.5),(455,600))):
        slab(k,f"stringer-{n+1}","pallet",stringer,0,(x0,x1),(100,122),(-400,400))
        for j,(z0,z1) in enumerate(((-400,-300),(-72.5,72.5),(300,400))):
            slab(k,f"block-{n+1}-{j+1}","pallet",block,0,(x0,x1),(22,100),(z0,z1))
    for n,(z0,z1) in enumerate(((-400,-300),(-72.5,72.5),(300,400))):
        slab(k,f"bottom-board-{n+1}","pallet",skid,0,(-600,600),(0,22),(z0,z1))
def life(k):
    pallet(k,"50")
    slab(k,"stamp-upper","pallet","K",0,(-40,40),(68,80),(-401,-400),role="texture")
    slab(k,"stamp-lower","pallet","K",0,(-40,14),(44,56),(-401,-400),role="texture")
    for name,x0,x1 in (("back",-250,-190),("front",160,220)):
        slab(k,f"bearer-{name}","pallet","L",1,(x0,x1),(144,224),(-380,380))
        slab(k,f"bearer-{name}-cut","pallet","D",1,(x0,x1),(144,224),(-382,-380))
    slab(k,"panel-back","unit","W",2,(-280,-265),(224,1074),(-375,375))
    slab(k,"panel-bottom","unit","W",2,(-265,250),(224,239),(-375,375))
    slab(k,"panel-top","unit","W",2,(-265,250),(1059,1074),(-375,375))
    slab(k,"panel-right","unit","W",2,(-265,250),(239,1059),(-375,-360))
    slab(k,"panel-left","unit","L",2,(-265,250),(239,1059),(360,375))
    slab(k,"foam-body","unit","D",3,(-265,238),(239,980),(-360,360))
    slab(k,"slot-dark","unit","K",3,(214,238),(980,1034),(-360,360),role="texture")
    sheet(k,"fascia","unit","W",2,[(924,-375),(924,375),(1074,375),(1074,-375)],(250,270),holes=([(980,-315),(980,-65),(1033,-65),(1033,-315)],[(980,65),(980,315),(1033,315),(1033,65)]))
    slab(k,"shade-fascia","unit","K",3,(238,241),(872,980),(-360,360),role="texture")
    sheet(k,"shade-wall","unit","K",3,[(239,-360),(239,-346),(872,-306),(872,-360)],(238,241),role="texture")
    sheet(k,"shade-exchanger","unit","K",3,[(326,14),(431,-156),(500,-150),(720,100),(641,204),(431,204)],(238,241),role="texture")
    sheet(k,"exchanger","unit","W",4,HEXAGON,(241,247))
    sheet(k,"exchanger-facet","unit","D",4,[(354,0),(457,166),(663,166),(639,126),(481,126),(402,0)],(247,249),role="texture")
    for n,(y,a,b) in enumerate(((640,-140,60),(580,-140,20),(520,-140,-20))):
        stroke(k,f"exchanger-plate-{n+1}","unit","K",4,f"249,{y},{a},6 249,{y},{b},0")
    for name,z in (("right",-265),("left",265)):
        profile(k,f"fan-cover-{name}","unit","K","x",M[6],f"238,335,{z},75,75 247,335,{z},75,75",exp=2)
        stroke(k,f"fan-cover-{name}-glint","unit","W",6,f"248,342,{z-46},7 248,388,{z-8},0")
    stroke(k,"limescale-run","unit","W",3,"240,380,152,3 240,246,160,11")
    slab(k,"filter-fixed-cap","unit","K",6,(270,285),(974,1034),(-320,-60))
    slab(k,"filter-fixed-grip","unit","W",6,(285,287),(998,1010),(-225,-155),role="texture")
    slab(k,"filter-media","filter","D",5,(80,420),(982,1031),(70,310))
    for n,x in enumerate((300,328,356,384)):
        slab(k,f"filter-pleat-{n+1}","filter","K",5,(x,x+10),(981,1032),(69,311),role="texture")
    slab(k,"filter-cap","filter","K",6,(420,435),(974,1034),(60,320))
    slab(k,"filter-grip","filter","W",6,(435,437),(998,1010),(155,225),role="texture")
    slab(k,"display","unit","K",12,(270,271),(986,1024),(-42,42),role="texture")
    for name,x,z,top in STUBS:
        pipe(k,f"collar-{name}","K",6,x,z,(1074,1096),79,71)
        pipe(k,f"duct-{name}","W",9,x,z,(1096,top),81.5,76)
        bore(k,f"bore-{name}","K",x,z,(1075,top-14),75.5)
    profile(k,"trap","unit","W","y",M[7],"100,174,150,20,20 100,224,150,20,20",exp=2)
    profile(k,"drain-hose","unit","K","y",M[8],"100,150,150,12.5,12.5 100,174,150,12.5,12.5",exp=2)
    slab(k,"rail","bracket","K",10,(-296,-280),(1000,1045),(-300,300),front=-0.4)
    for name,z in (("right",-270),("left",270)):
        slab(k,f"spacer-{name}","unit","K",11,(-296,-280),(254,294),(z-20,z+20),front=-0.4)
    flank(k,"side-shade","unit","L",2,[(222,239),(250,239),(250,924),(190,924)],(-376,-375),role="texture")
    slab(k,"label-ghost","unit","L",13,(-200,-64),(268,360),(-376,-375),role="texture")
    slab(k,"type-plate","unit","W",13,(-200,-100),(300,360),(-378,-375))
    slab(k,"type-line-upper","unit","K",13,(-186,-114),(336,346),(-379,-378),role="texture")
    slab(k,"type-line-lower","unit","K",13,(-186,-144),(314,324),(-379,-378),role="texture")
    stroke(k,"scratch-long","unit","K",2,"-140,700,-376,5 -8,888,-376,0")
    stroke(k,"scratch-short","unit","K",2,"-96,700,-376,4 -22,806,-376,0")
    stroke(k,"handling-scuff-upper","unit","K",2,"40,300,-376,5 160,336,-376,0")
    stroke(k,"handling-scuff-lower","unit","K",2,"64,276,-376,4 150,302,-376,0")
    flank(k,"dust-edge","unit","L",2,[(-265,1074),(-225,1074),(-225,1076),(-265,1076)],(-360,360),role="texture")
    leaf(k,"cover-plate","W",2,(0,700),(0,12),(-375,375))
    leaf(k,"cover-lining","L",3,(15,685),(12,18),(-360,360),role="texture")
    leaf(k,"cover-rim-lower","W",2,(0,15),(12,28),(-375,375))
    leaf(k,"cover-rim-upper","W",2,(685,700),(12,28),(-375,375))
    leaf(k,"cover-rim-right","W",2,(15,685),(12,28),(-375,-360))
    leaf(k,"cover-rim-left","W",2,(15,685),(12,28),(360,375))
    for name,a,b in (("long",(290,-300),(326,-160)),("short",(120,110),(160,210))):
        k.cone(f"cover-scuff-{name}","cover","black",(a[0]/1000,-0.0005,a[1]/1000),(b[0]/1000,-0.0005,b[1]/1000),0.005,0.0,z=(None,-0.274,None),local=True,material=M[2])
def middle(k):
    pallet(k,"100")
    for name,x0,x1 in (("back",-250,-190),("front",160,220)):
        slab(k,f"bearer-{name}","pallet","K",1,(x0,x1),(144,224),(-380,380))
    sheet(k,"casing","unit","W",2,[(224,-375),(224,375),(1074,375),(1074,-375)],(-274,250),holes=([(249,-350),(249,350),(1049,350),(1049,-350)],))
    slab(k,"panel-back","unit","W",2,(-280,-274),(224,1074),(-375,375),role="texture")
    slab(k,"side-shade","unit","L",2,(-272,242),(232,1066),(375,379),role="texture")
    slab(k,"foam-body","unit","D",3,(-274,226),(249,974),(-350,350),role="texture")
    slab(k,"slot-dark","unit","K",3,(196,226),(974,1034),(-350,350),role="texture")
    sheet(k,"fascia","unit","W",2,[(924,-375),(924,375),(1074,375),(1074,-375)],(250,270),holes=([(976,-315),(976,-65),(1032,-65),(1032,-315)],[(976,65),(976,315),(1032,315),(1032,65)]))
    slab(k,"shade-fascia","unit","K",3,(226,232),(854,974),(-350,350),role="texture")
    sheet(k,"shade-exchanger","unit","K",3,[(306,20),(411,-150),(500,-150),(720,100),(641,226),(411,226)],(226,232),role="texture")
    sheet(k,"exchanger","unit","W",4,HEXAGON,(232,246))
    for name,z in (("right",-265),("left",265)):
        profile(k,f"fan-cover-{name}","unit","K","x",M[6],f"226,335,{z},75,75 244,335,{z},75,75",exp=2)
    slab(k,"filter-fixed-cap","unit","K",6,(270,285),(974,1034),(-320,-60))
    slab(k,"filter-media","filter","D",5,(80,420),(976,1032),(66,314))
    slab(k,"filter-cap","filter","K",6,(420,435),(974,1034),(60,320))
    for name,x,z,top in STUBS:
        pipe(k,f"duct-{name}","W",9,x,z,(1074,top),81.5,66)
        bore(k,f"bore-{name}","K",x,z,(1075,top-16),65.5)
    slab(k,"rail","bracket","K",10,(-296,-280),(1000,1045),(-300,300),front=-0.4)
    profile(k,"trap","unit","K","y",M[7],"100,150,150,20,20 100,224,150,20,20",exp=2)
    stroke(k,"scratch-long","unit","K",2,"-150,640,-377,10 16,877,-377,0")
    leaf(k,"cover-core","K",2,(0,700),(4,24),(-375,375))
    leaf(k,"cover-face","W",2,(14,686),(0,4),(-361,361),role="texture")
    leaf(k,"cover-lining","L",3,(60,676),(24,28),(-351,351),role="texture")
def coarse(k):
    slab(k,"deck","pallet","W",0,(-600,600),(100,144),(-400,400))
    for n,(z0,z1) in enumerate(((-400,-300),(-72,72),(300,400))):
        flank(k,f"runner-{n+1}","pallet","K",0,[(-600,0),(600,0),(600,100),(455,100),(455,30),(72,30),(72,100),(-72,100),(-72,30),(-455,30),(-455,100),(-600,100)],(z0,z1))
    for name,x0,x1 in (("back",-250,-190),("front",160,220)):
        slab(k,f"bearer-{name}","pallet","K",1,(x0,x1),(144,224),(-375,375))
    sheet(k,"casing","unit","W",2,[(224,-375),(224,375),(1074,375),(1074,-375)],(-272,250),holes=([(264,-335),(264,335),(924,335),(924,-335)],))
    slab(k,"panel-back","unit","W",2,(-280,-272),(224,1074),(-375,375),role="texture")
    slab(k,"side-shade","unit","L",2,(-265,235),(239,1059),(375,383),role="texture")
    slab(k,"open-front","unit","K",3,(190,212),(264,924),(-335,335),role="texture")
    sheet(k,"exchanger","unit","W",4,[(340,0),(448,-180),(672,-180),(780,0),(672,180),(448,180)],(212,236),role="texture")
    slab(k,"fascia","unit","W",2,(250,270),(924,1074),(-375,375))
    slab(k,"filter-fixed-cap","unit","K",6,(270,300),(974,1034),(-320,-60))
    slab(k,"filter","filter","K",5,(80,450),(974,1034),(60,320))
    for name,x,z,top in STUBS:
        pipe(k,f"duct-{name}","W",9,x,z,(1074,top),80,50)
        bore(k,f"bore-{name}","K",x,z,(1076,top-6),50)
    slab(k,"rail","bracket","K",10,(-310,-280),(1000,1045),(-300,300),front=-0.4)
    leaf(k,"cover-core","K",2,(0,700),(0,26),(-375,375))
    leaf(k,"cover-face","W",2,(30,650),(-6,0),(-345,345),role="texture")
    leaf(k,"cover-inside","W",2,(80,670),(26,32),(-345,345),role="texture")
def sign(k):
    slab(k,"pallet","pallet","W",0,(-600,600),(0,144),(-400,400))
    slab(k,"bearers","pallet","K",1,(-250,220),(144,224),(-375,375))
    flank(k,"casing","unit","W",2,[(-280,224),(240,224),(240,904),(270,904),(270,1074),(-280,1074)],(-375,375),front=0.24)
    slab(k,"open-front","unit","K",3,(240,255),(224,904),(-375,375),role="texture")
    sheet(k,"exchanger","unit","W",4,[(320,0),(435,-200),(685,-200),(800,0),(685,200),(435,200)],(255,270),role="texture")
    slab(k,"filter","filter","K",5,(80,435),(966,1042),(60,320))
    for name,x,z,top in STUBS:
        profile(k,f"duct-{name}","unit","K","y",M[9],f"{x},1074,{z},80,80 {x},1264,{z},80,80",exp=2)
    leaf(k,"cover-core","K",2,(0,700),(0,75),(-375,375))
    leaf(k,"cover-face","W",2,(60,640),(-7,0),(-315,315),role="texture")
    leaf(k,"cover-inside","W",2,(60,640),(75,82),(-315,315),role="texture")
def figure(k,s):
    {"50":life,"100":middle,"200":coarse,"500":sign}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)

"""🔆 A white block of thin sheets ruled by black joints, strapped crosswise on a low pallet; on top one loose sheet lies on its face, yellowed back up, black box, cable loops and folded black legs between two rails, and stands up as a black pane with white glints."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-pv-module-pallet"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["aluminium-anodised","solar-glass","cell-encapsulant","backsheet-yellowed","box-polymer","pallet-softwood","solid-board","pet-strap"]
NOTES=text("A white block of thin sheets ruled by black joints, strapped crosswise on a low pallet; on top one loose sheet lies on its face with its yellowed back, black box, cable loops and folded black legs showing, and stands up in the sun as a black pane with white glints.","Ein weißer Block dünner Tafeln, von schwarzen Fugen liniert und kreuzweise auf eine niedrige Palette gebändert; obenauf liegt eine lose Tafel auf dem Gesicht und zeigt vergilbten Rücken, schwarze Dose, Kabelschlaufen und eingeklappte schwarze Beine; in der Sonne steht sie als schwarze Scheibe mit weißen Lichtern.")
DECISIONS=bilingual_decisions([["All 24 sheets as white edges with black joints that run unbroken from corner board to corner board, against toned shadow sides; dark-toned corner boards with white scuffs, black straps; the loose module with a toned back, two dark browned patches, a white label ghost, black box, cable loops and legs, white slotted rails, and on its face a black pane with the white grid of 6 x 10 cells, two glints, a toned dirt band and four white clamp bites; white deck boards on toned blocks.","Alle 24 Tafeln als weiße Kanten mit schwarzen Fugen, die ununterbrochen von Kantenpappe zu Kantenpappe laufen, vor getönten Schattenseiten; dunkel getönte Kantenpappen mit weißen Schrammen, schwarze Bänder; das lose Modul mit getöntem Rücken, zwei dunklen Bräunungen, weißem Etikettenschatten, schwarzer Dose, Kabelschlaufen und Beinen, weißen Nutschienen und auf der Vorderseite einer schwarzen Scheibe mit dem weißen Raster aus 6 x 10 Zellen, zwei Lichtern, getöntem Schmutzband und vier weißen Klemmbissen; weiße Deckbretter auf getönten Klötzen."],["Twelve white layers with unbroken black joints, toned shadow sides and dark-toned corner boards; the loose module with a black edge, white rim, toned back with two dark patches, black box, cables, rails and legs, and a black pane of 3 x 5 fields with one glint; black deck on toned blocks.","Zwölf weiße Lagen mit ununterbrochenen schwarzen Fugen, getönte Schattenseiten und dunkel getönte Kantenpappen; das lose Modul mit schwarzer Kante, weißem Rand, getöntem Rücken mit zwei dunklen Flecken, schwarzer Dose, Kabeln, Schienen und Beinen und einer schwarzen Scheibe aus 3 x 5 Feldern mit einem Licht; schwarzes Deck auf getönten Klötzen."],["Six white layers with a black shadow corner on a black pallet, two black straps; the loose module a black edge with white rim, its yellowed back is the one tone, its face a black pane with one glint; black box, rails and legs.","Sechs weiße Lagen mit schwarzer Schattenecke auf schwarzer Palette, zwei schwarze Bänder; das lose Modul eine schwarze Kante mit weißem Rand, sein vergilbter Rücken ist der eine Ton, sein Gesicht eine schwarze Scheibe mit einem Licht; schwarze Dose, Schienen und Beine."],["A sign: a white block with two black layer lines and a black shadow corner between a black pallet and a black lid; the lid turns up as a black pane in a white rim on black legs.","Ein Zeichen: ein weißer Block mit zwei schwarzen Lagenlinien und schwarzer Schattenecke zwischen schwarzer Palette und schwarzem Deckel; der Deckel stellt sich als schwarze Scheibe im weißen Rand auf schwarze Beine."]],["True module, stack, pallet and stand; the visible rim is 30, 55, 90 and 180 mm wide instead of 11 mm, joints are 10, 20, 40 and 100 mm; the loose module is 75 mm thick at 1:500 and takes the rails in.","Wahres Modul, wahrer Stapel, wahre Palette und wahrer Ständer; der sichtbare Rand ist 30, 55, 90 und 180 mm breit statt 11 mm, die Fugen 10, 20, 40 und 100 mm; bei 1:500 ist das lose Modul 75 mm dick und nimmt die Schienen auf."],["Busbars of the cells, frame corner joints, hinge bolts, ground pegs, the strap runs under the deck and any lettering.","Stromschienen der Zellen, Rahmenecken, Scharnierbolzen, Erdnägel, die Bandstücke unter dem Deck und jede Beschriftung."])
VOLUME_DECISIONS=DECISIONS
def rect(a,b):
    return P([(a[0],b[0]),(a[1],b[0]),(a[1],b[1]),(a[0],b[1])])
def turned(points):
    """🔄 The ring counter-clockwise."""
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area>0 else points[::-1]
def slab(k,id,bone,ink,slot,x,y,z,role="body",views="efp"):
    """🧱 One sharp box of the pallet load from its three world spans in millimetres."""
    x,y,z=[(v[0]/1000,v[1]/1000) for v in (x,y,z)]
    k.box(id,bone,SWATCH[ink],((x[0]+x[1])/2,(y[0]+y[1])/2,(z[0]+z[1])/2),(x[1]-x[0],y[1]-y[0],z[1]-z[0]),material=M[slot],role=role)
    if "e" in views:
        k.el(id,bone,rect(x,y),SWATCH[ink],role=role,z=-z[0])
    if "f" in views:
        k.fr(id,bone,rect(z,y),SWATCH[ink],role=role,z=x[1])
    if "p" in views:
        k.pl(id,bone,rect(x,z),SWATCH[ink],role=role,z=y[1])
def side(k,id,ink,slot,points,z,bone="stock"):
    """◩ A flat figure on the far long side of the stack, unseen in the elevation, corners `(x, y)` in millimetres."""
    k.ext(id,bone,SWATCH[ink],"side",turned([(x/1000,y/1000) for x,y in points]),z[0]/1000,z[1]/1000,material=M[slot],role="texture")
def ahead(k,id,ink,slot,points,x,bone="stock"):
    """◪ A flat figure on the front of the stack, corners `(z, y)` in millimetres."""
    ring=[(z/1000,y/1000) for z,y in points]
    k.ext(id,bone,SWATCH[ink],"front",turned([(y,z) for z,y in ring]),x[0]/1000,x[1]/1000,material=M[slot],role="texture")
    k.fr(id,bone,P(ring),SWATCH[ink],role="texture",z=x[1]/1000)
def above(k,id,ink,slot,points,y,bone="stock"):
    """⬒ A flat figure on the top of the stack, corners `(x, z)` in millimetres."""
    ring=[(x/1000,z/1000) for x,z in points]
    k.ext(id,bone,SWATCH[ink],"top",turned([(z,x) for x,z in ring]),y[0]/1000,y[1]/1000,material=M[slot],role="texture")
    k.pl(id,bone,P(ring),SWATCH[ink],role="texture",z=y[1]/1000)
def part(k,id,bone,ink,slot,points,v,role="body",views="efp"):
    """🔆 One plate of the loose module, its rails or legs in the frame of its own bone: corners `(u, w)` or two spans, pushed through the thickness `v`, all in millimetres, so that it turns with the module; ahead of the stack in the front view, where it stands in the sun."""
    if len(points)==2:
        (a,b),(c,d)=points
        points=[(a,c),(b,c),(b,d),(a,d)]
    ox,oy=[c*1000 for c in k.frames[bone]["o"][:2]]
    x=[(ox-u)/1000 for u,w in points]
    z=[w/1000 for u,w in points]
    y=((oy-v[1])/1000,(oy-v[0])/1000)
    k.ext(id,bone,SWATCH[ink],"top",turned(list(zip(z,x))),y[0],y[1],material=M[slot],role=role)
    if "e" in views:
        k.el(id,bone,rect((min(x),max(x)),y),SWATCH[ink],role=role,z=-min(z))
    flat=R([(u/1000,w/1000) for u,w in points])
    solid={"kind":"extruded","sweep":"v","z0":round(v[0]/1000,5),"z1":round(v[1]/1000,5)}
    if "f" in views:
        k.fr(id,bone,flat,SWATCH[ink],role=role,z=2+max(x),solid=solid)
    if "p" in views:
        k.pl(id,bone,flat,SWATCH[ink],role=role,z=y[1],solid=solid)
def pen(k,id,bone,slot,ends,ink="K"):
    """🖌️ One tapered stroke, two ends `x,y,z,radius` in millimetres."""
    (a,r),(b,t)=[(tuple(float(v)/1000 for v in e.split(",")[:3]),float(e.split(",")[3])/1000) for e in ends.split()]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=M[slot])
def corner(k,name,x,z,wide,ink="D"):
    """📐 One solid board corner strip, L-shaped in plan; `x` and `z` are its outer edge, then the direction inwards."""
    (x0,sx),(z0,sz)=x,z
    ring=[(x0,z0),(x0+sx*wide,z0),(x0+sx*wide,z0+sz*8),(x0+sx*8,z0+sz*8),(x0+sx*8,z0+sz*wide),(x0,z0+sz*wide)]
    ring=[(a/1000,b/1000) for a,b in ring]
    k.ext(name,"protectors",SWATCH[ink],"top",turned([(b,a) for a,b in ring]),.144,1.103,material=M[6])
    xs,zs=sorted((x0/1000,(x0+sx*wide)/1000)),sorted((z0/1000,(z0+sz*wide)/1000))
    if z0<0:
        k.el(name,"protectors",rect(xs,(.144,1.103)),SWATCH[ink],z=.503)
    if sx<0:
        k.fr(name,"protectors",rect(zs,(.144,1.103)),SWATCH[ink],z=1.683)
    k.pl(name,"protectors",P(ring),SWATCH[ink],z=1.103)
def fifty(k):
    for n,z in (("right",(-505,-405)),("centre",(-50,50)),("left",(405,505))):
        slab(k,"skid-"+n,"pallet","K",5,(0,1700),(0,22),z)
        for r,x in (("rear",(0,145)),("middle",(778,922)),("front",(1555,1700))):
            slab(k,f"block-{r}-{n}","pallet","L",5,x,(22,100),z)
    for r,x in (("rear",(0,145)),("middle",(778,922)),("front",(1555,1700))):
        slab(k,"cross-board-"+r,"pallet","K",5,x,(100,114),(-505,505))
    for n,z in ((1,-505),(2,-353),(3,-202),(4,-50),(5,102),(6,253),(7,405)):
        slab(k,f"deck-board-{n}","pallet","W",5,(0,1700),(114,144),(z,z+100))
    pen(k,"grain-deck-1","pallet",5,"180,133,-505,5 520,127,-505,0")
    pen(k,"grain-deck-2","pallet",5,"1480,125,-505,5 1010,131,-505,0")
    pen(k,"split-block-rear","pallet",5,"30,90,-505,6 74,34,-505,0")
    pen(k,"split-block-front","pallet",5,"1672,30,-505,6 1622,82,-505,0")
    pen(k,"split-block-left","pallet",5,"1700,92,486,6 1700,40,440,0")
    pen(k,"split-block-centre","pallet",5,"1700,30,-34,5 1700,78,6,0")
    slab(k,"stack","stock","W",0,(25,1675),(144,1094),(-495,495),views="")
    k.el("stack","stock",rect((.025,1.675),(.144,1.104)),"white",z=.495)
    k.fr("stack","stock",rect((-.495,.495),(.144,1.104)),"white",z=1.675)
    k.pl("stack","stock",rect((.025,1.675),(-.495,.495)),"white",z=1.094)
    side(k,"stack-shade-left","L",0,[(1675,144),(1675,1104),(25,1104),(25,144)],(495,496))
    ahead(k,"stack-shade-front","L",0,[(495,144),(495,1104),(-495,1104),(-495,144)],(1675,1676))
    for n,y in enumerate((184,224,264,304,344,384,424,464,504,544,584,624,664,704,744,784,824,864,904,944,984,1024,1064),1):
        slab(k,f"joint-{n:02d}","stock","K",0,(23,1677),(y-3,y+3),(-497,497),role="texture",views="ef")
    slab(k,"stack-rim-rear","stock","W",0,(25,70),(1094,1104),(-495,495),views="p")
    slab(k,"stack-rim-front","stock","W",0,(1630,1675),(1094,1104),(-495,495),views="p")
    slab(k,"stack-rim-right","stock","W",0,(70,1630),(1094,1104),(-495,-450),views="p")
    slab(k,"stack-rim-left","stock","W",0,(70,1630),(1094,1104),(450,495),views="p")
    slab(k,"stack-pane","stock","K",1,(70,1630),(1094,1099),(-450,450),views="p")
    for n,x in enumerate((214,373,532,691,850,1009,1168,1327,1486),1):
        slab(k,f"stack-cell-row-{n}","stock","W",2,(x-9,x+9),(1099,1101),(-450,450),role="texture",views="p")
    for n,z in enumerate((-318,-159,0,159,318),1):
        slab(k,f"stack-cell-column-{n}","stock","W",2,(70,1630),(1099,1101),(z-9,z+9),role="texture",views="p")
    above(k,"stack-pane-glint-1","W",1,[(500,-400),(660,-400),(1120,400),(960,400)],(1099,1102.5))
    above(k,"stack-pane-glint-2","W",1,[(720,-400),(765,-400),(1225,400),(1180,400)],(1099,1102.5))
    corner(k,"protector-rear-right",(17,1),(-503,1),60)
    corner(k,"protector-rear-left",(17,1),(503,-1),60)
    corner(k,"protector-front-right",(1683,-1),(-503,1),60)
    corner(k,"protector-front-left",(1683,-1),(503,-1),60)
    pen(k,"scuff-rear-1","protectors",6,"26,330,-503,5 60,382,-503,0","W")
    pen(k,"scuff-rear-2","protectors",6,"40,322,-503,5 68,364,-503,0","W")
    pen(k,"scuff-rear-3","protectors",6,"66,930,-503,6 34,884,-503,0","W")
    pen(k,"scuff-front-1","protectors",6,"1674,960,-503,6 1636,1012,-503,0","W")
    pen(k,"scuff-front-2","protectors",6,"1670,470,-503,5 1634,428,-503,0","W")
    pen(k,"scuff-ahead-1","protectors",6,"1683,300,-492,6 1683,356,-456,0","W")
    pen(k,"scuff-ahead-2","protectors",6,"1683,960,494,6 1683,906,456,0","W")
    pen(k,"scuff-ahead-3","protectors",6,"1683,930,494,5 1683,884,462,0","W")
    for n,x in (("rear",375),("front",1325)):
        slab(k,f"strap-{n}-right","straps","K",7,(x-8,x+8),(118,1104),(-506,-503),views="ef")
        slab(k,f"strap-{n}-left","straps","K",7,(x-8,x+8),(118,1104),(503,506),views="f")
        slab(k,f"strap-{n}-top","straps","K",7,(x-8,x+8),(1104,1104.8),(-506,506),views="p")
    slab(k,"girth-right","straps","K",7,(16,1684),(636,652),(-505,-503),views="e")
    slab(k,"girth-left","straps","K",7,(16,1684),(636,652),(503,505),views="")
    slab(k,"girth-front","straps","K",7,(1683,1685),(636,652),(-505,505),views="f")
    slab(k,"girth-rear","straps","K",7,(15,17),(636,652),(-505,505),views="")
    part(k,"rim-ridge","module","W",0,((0,30),(-495,495)),(-40,0))
    part(k,"rim-eave","module","W",0,((1620,1650),(-495,495)),(-40,0))
    part(k,"rim-right","module","W",0,((30,1620),(-495,-465)),(-40,0))
    part(k,"rim-left","module","W",0,((30,1620),(465,495)),(-40,0),views="fp")
    k.el("module-side","module",rect((.025,1.675),(1.105,1.145)),"white",z=.4951)
    part(k,"pane","module","K",1,((30,1620),(-465,465)),(-6,-3),views="fp")
    for n,u in enumerate((189,348,507,666,825,984,1143,1302,1461),1):
        part(k,f"cell-row-{n}","module","W",2,((u-9,u+9),(-465,465)),(-3,-1.8),role="texture",views="fp")
    for n,w in enumerate((-318,-159,0,159,318),1):
        part(k,f"cell-column-{n}","module","W",2,((30,1620),(w-9,w+9)),(-3,-1.8),role="texture",views="fp")
    part(k,"pane-glint-1","module","W",1,[(1290,-400),(1290,-240),(330,190),(330,30)],(-3,-1),role="texture",views="fp")
    part(k,"pane-glint-2","module","W",1,[(1290,-180),(1290,-135),(330,295),(330,250)],(-3,-1),role="texture",views="fp")
    part(k,"dirt-band","module","L",1,[(1620,-465),(1620,465),(1566,465),(1548,330),(1572,190),(1544,40),(1562,-110),(1536,-250),(1560,-380),(1552,-465)],(-3,-.6),role="texture",views="fp")
    for n,u in ((1,390),(2,1190)):
        part(k,f"clamp-bite-{n}-right","module","W",0,((u,u+70),(-466,-438)),(-3,0),role="texture",views="fp")
        part(k,f"clamp-bite-{n}-left","module","W",0,((u,u+70),(438,466)),(-3,0),role="texture",views="fp")
    part(k,"backsheet","module-back","L",3,((30,1620),(-465,465)),(-10,-6),views="fp")
    part(k,"browning-1","module-back","D",3,[(505,120),(590,96),(668,140),(690,236),(640,330),(556,344),(488,268)],(-12,-10),role="texture",views="fp")
    part(k,"browning-2","module-back","D",3,[(1060,-330),(1130,-372),(1206,-344),(1226,-250),(1180,-168),(1096,-150),(1040,-232)],(-12,-10),role="texture",views="fp")
    part(k,"label-ghost","module-back","W",3,((820,960),(-55,55)),(-12,-10),role="texture",views="fp")
    part(k,"junction-box","module-back","K",4,((120,235),(-55,55)),(-30,-10),views="fp")
    for n,s in (("plus",1),("minus",-1)):
        part(k,"cable-"+n,"module-back","K",4,[(235,25*s),(705,25*s),(705,205*s),(365,205*s),(365,195*s),(695,195*s),(695,35*s),(235,35*s)],(-18,-12),role="texture",views="fp")
        part(k,"connector-"+n,"module-back","K",4,((306,374),(189 if s>0 else -211,211 if s>0 else -189)),(-26,-10),role="texture",views="fp")
    for b in ("rail-upper","rail-lower"):
        part(k,b,b,"W",0,((0,40),(-505,505)),(-40,0))
        part(k,b+"-slot",b,"K",0,((14,26),(-506,506)),(-41,-27),role="texture")
        part(k,b+"-bracket-right",b,"K",0,((40,82),(-423,-377)),(-36,-2))
        part(k,b+"-bracket-left",b,"K",0,((40,82),(377,423)),(-36,-2),views="fp")
    for b,l in (("leg-upper",772),("leg-lower",297)):
        part(k,b+"-right",b,"K",0,((-15,l-15),(-415,-385)),(-15,15))
        part(k,b+"-left",b,"K",0,((-15,l-15),(385,415)),(-15,15),views="fp")
        part(k,b+"-foot-right",b,"K",0,((l-15,l),(-440,-360)),(-20,20))
        part(k,b+"-foot-left",b,"K",0,((l-15,l),(360,440)),(-20,20),views="fp")
def hundred(k):
    for n,z in (("right",(-505,-405)),("centre",(-50,50)),("left",(405,505))):
        slab(k,"skid-"+n,"pallet","K",5,(0,1700),(0,22),z)
        for r,x in (("rear",(0,145)),("middle",(778,922)),("front",(1555,1700))):
            slab(k,f"block-{r}-{n}","pallet","L",5,x,(22,104),z)
    slab(k,"deck","pallet","K",5,(0,1700),(104,144),(-505,505))
    slab(k,"stack","stock","W",0,(25,1675),(144,1092),(-495,495),views="")
    k.el("stack","stock",rect((.025,1.675),(.144,1.104)),"white",z=.495)
    k.fr("stack","stock",rect((-.495,.495),(.144,1.104)),"white",z=1.675)
    k.pl("stack","stock",rect((.025,1.675),(-.495,.495)),"white",z=1.092)
    side(k,"stack-shade-left","L",0,[(1675,144),(1675,1104),(25,1104),(25,144)],(495,498))
    ahead(k,"stack-shade-front","L",0,[(495,144),(495,1104),(-495,1104),(-495,144)],(1675,1678))
    for n,y in enumerate((224,304,384,464,544,624,704,784,864,944,1024),1):
        slab(k,f"joint-{n:02d}","stock","K",0,(20,1680),(y-10,y+10),(-500,500),role="texture",views="ef")
    slab(k,"stack-rim-rear","stock","W",0,(25,80),(1092,1104),(-495,495),views="p")
    slab(k,"stack-rim-front","stock","W",0,(1620,1675),(1092,1104),(-495,495),views="p")
    slab(k,"stack-rim-right","stock","W",0,(80,1620),(1092,1104),(-495,-440),views="p")
    slab(k,"stack-rim-left","stock","W",0,(80,1620),(1092,1104),(440,495),views="p")
    slab(k,"stack-pane","stock","K",1,(80,1620),(1092,1096),(-440,440),views="p")
    for n,x in enumerate((388,696,1004,1312),1):
        slab(k,f"stack-cell-row-{n}","stock","W",2,(x-16,x+16),(1096,1099),(-440,440),role="texture",views="p")
    for n,z in enumerate((-147,147),1):
        slab(k,f"stack-cell-column-{n}","stock","W",2,(80,1620),(1096,1099),(z-16,z+16),role="texture",views="p")
    above(k,"stack-pane-glint","W",1,[(560,-370),(760,-370),(1190,370),(990,370)],(1096,1102))
    corner(k,"protector-rear-right",(17,1),(-503,1),75)
    corner(k,"protector-rear-left",(17,1),(503,-1),75)
    corner(k,"protector-front-right",(1683,-1),(-503,1),75)
    corner(k,"protector-front-left",(1683,-1),(503,-1),75)
    for n,x in (("rear",375),("front",1325)):
        slab(k,f"strap-{n}-right","straps","K",7,(x-11,x+11),(110,1104),(-508,-502),views="ef")
        slab(k,f"strap-{n}-left","straps","K",7,(x-11,x+11),(110,1104),(502,508),views="f")
        slab(k,f"strap-{n}-top","straps","K",7,(x-11,x+11),(1104,1104.8),(-508,508),views="p")
    slab(k,"girth-right","straps","K",7,(14,1686),(654,674),(-506,-502),views="e")
    slab(k,"girth-left","straps","K",7,(14,1686),(654,674),(502,506),views="")
    slab(k,"girth-front","straps","K",7,(1683,1687),(654,674),(-506,506),views="f")
    slab(k,"girth-rear","straps","K",7,(13,17),(654,674),(-506,506),views="")
    part(k,"rim-ridge","module","W",0,((0,55),(-495,495)),(-40,0),views="fp")
    part(k,"rim-eave","module","W",0,((1595,1650),(-495,495)),(-40,0),views="fp")
    part(k,"rim-right","module","W",0,((55,1595),(-495,-440)),(-40,0),views="fp")
    part(k,"rim-left","module","W",0,((55,1595),(440,495)),(-40,0),views="fp")
    part(k,"edge-right","module","K",0,((0,1650),(-499,-495)),(-39,-1))
    part(k,"edge-left","module","K",0,((0,1650),(495,499)),(-39,-1),views="fp")
    part(k,"edge-ridge","module","K",0,((-4,0),(-499,499)),(-39,-1))
    part(k,"edge-eave","module","K",0,((1650,1654),(-499,499)),(-39,-1))
    part(k,"pane","module","K",1,((55,1595),(-440,440)),(-12,-7),views="fp")
    for n,u in enumerate((363,671,979,1287),1):
        part(k,f"cell-row-{n}","module","W",2,((u-16,u+16),(-440,440)),(-7,-4),role="texture",views="fp")
    for n,w in enumerate((-147,147),1):
        part(k,f"cell-column-{n}","module","W",2,((55,1595),(w-16,w+16)),(-7,-4),role="texture",views="fp")
    part(k,"pane-glint","module","W",1,[(1240,-370),(1240,-180),(380,220),(380,30)],(-7,-1),role="texture",views="fp")
    part(k,"backsheet","module-back","L",3,((55,1595),(-440,440)),(-17,-12),views="fp")
    part(k,"browning-1","module-back","D",3,[(500,110),(600,80),(700,140),(700,260),(630,350),(530,340),(470,240)],(-20,-17),role="texture",views="fp")
    part(k,"browning-2","module-back","D",3,[(1030,-340),(1130,-390),(1230,-340),(1240,-220),(1170,-140),(1070,-140),(1010,-240)],(-20,-17),role="texture",views="fp")
    part(k,"junction-box","module-back","K",4,((115,240),(-62,62)),(-32,-17),views="fp")
    for n,s in (("plus",1),("minus",-1)):
        part(k,"cable-"+n,"module-back","K",4,[(240,20*s),(715,20*s),(715,215*s),(350,215*s),(350,195*s),(695,195*s),(695,40*s),(240,40*s)],(-26,-20),role="texture",views="fp")
    for b in ("rail-upper","rail-lower"):
        part(k,b,b,"K",0,((0,40),(-505,505)),(-40,0))
    for b,l in (("leg-upper",772),("leg-lower",297)):
        part(k,b+"-right",b,"K",0,((-22,l),(-415,-385)),(-15,15))
        part(k,b+"-left",b,"K",0,((-22,l),(385,415)),(-15,15),views="fp")
def two_hundred(k):
    slab(k,"plate","pallet","K",5,(0,1700),(100,144),(-505,505))
    for n,z in (("right",(-505,-405)),("centre",(-50,50)),("left",(405,505))):
        for r,x in (("rear",(0,145)),("middle",(778,922)),("front",(1555,1700))):
            slab(k,f"foot-{r}-{n}","pallet","K",5,x,(0,100),z)
    slab(k,"stack","stock","W",0,(25,1675),(144,1092),(-495,495),views="")
    k.el("stack","stock",rect((.025,1.675),(.144,1.104)),"white",z=.495)
    k.fr("stack","stock",rect((-.495,.495),(.144,1.104)),"white",z=1.675)
    k.pl("stack","stock",rect((.025,1.675),(-.495,.495)),"white",z=1.092)
    slab(k,"stack-pane","stock","K",1,(115,1585),(1092,1099),(-405,405),role="texture",views="p")
    above(k,"stack-pane-glint","W",1,[(560,-330),(800,-330),(1180,330),(940,330)],(1099,1104))
    ahead(k,"stack-shade-front","K",0,[(495,144),(495,1104),(395,1104),(395,144)],(1675,1683))
    side(k,"stack-shade-left","K",0,[(1675,144),(1675,1104),(1540,1104),(1540,144)],(495,503))
    for n,y in enumerate((304,464,624,784,944),1):
        slab(k,f"joint-{n}","stock","K",0,(17,1683),(y-20,y+20),(-503,503),role="texture",views="ef")
    for n,x in (("rear",375),("front",1325)):
        slab(k,f"strap-{n}-right","straps","K",7,(x-20,x+20),(100,1104),(-508,-495),views="ef")
        slab(k,f"strap-{n}-left","straps","K",7,(x-20,x+20),(100,1104),(495,508),views="f")
        slab(k,f"strap-{n}-top","straps","K",7,(x-20,x+20),(1099,1104.8),(-508,508),views="p")
    part(k,"module-core","module","K",0,((0,1650),(-495,495)),(-32,-10))
    k.el("module-side","module",rect((.025,1.675),(1.105,1.145)),"black",z=.4951)
    part(k,"module-face","module","W",0,((0,1650),(-495,495)),(-10,-5),views="fp")
    part(k,"pane","module","K",1,((90,1560),(-405,405)),(-5,0),role="texture",views="fp")
    part(k,"pane-glint","module","W",1,[(1200,-320),(1200,-90),(440,260),(440,30)],(0,5),role="texture",views="fp")
    part(k,"module-rear","module-back","W",0,((0,1650),(-495,495)),(-38,-32),views="fp")
    part(k,"backsheet","module-back","L",3,((90,1560),(-405,405)),(-44,-38),role="texture",views="fp")
    part(k,"junction-box","module-back","K",4,((110,245),(-70,70)),(-54,-44),role="texture",views="fp")
    for b in ("rail-upper","rail-lower"):
        part(k,b,b,"K",0,((0,40),(-505,505)),(-40,0))
    for b,l in (("leg-upper",772),("leg-lower",297)):
        part(k,b+"-right",b,"K",0,((-22,l),(-420,-380)),(-20,20))
        part(k,b+"-left",b,"K",0,((-22,l),(380,420)),(-20,20),views="fp")
def sign(k):
    side_ring=[(0,0),(145,0),(145,100),(778,100),(778,0),(922,0),(922,100),(1555,100),(1555,0),(1700,0),(1700,144),(0,144)]
    k.ext("pallet","pallet","black","side",[(x/1000,y/1000) for x,y in side_ring],-.505,.505,material=M[5])
    k.el("pallet","pallet",P([(x/1000,y/1000) for x,y in side_ring]),"black",z=.505)
    k.fr("pallet","pallet",rect((-.505,.505),(0,.144)),"black",z=1.7)
    k.pl("pallet","pallet",rect((0,1.7),(-.505,.505)),"black",z=.144)
    slab(k,"stack","stock","W",0,(25,1675),(144,1089),(-495,495),views="")
    k.el("stack","stock",rect((.025,1.675),(.144,1.105)),"white",z=.495)
    k.fr("stack","stock",rect((-.495,.495),(.144,1.105)),"white",z=1.675)
    k.pl("stack","stock",rect((.025,1.675),(-.495,.495)),"white",z=1.089)
    slab(k,"stack-pane","stock","K",1,(205,1495),(1089,1104),(-315,315),role="texture",views="p")
    for n,y in ((1,430),(2,750)):
        slab(k,f"joint-{n}","stock","K",0,(10,1690),(y-50,y+50),(-505,505),role="texture",views="ef")
    ahead(k,"stack-shade-front","K",0,[(495,144),(495,1105),(315,1105),(315,144)],(1675,1690))
    part(k,"module-core","module","K",0,((0,1650),(-495,495)),(-58,-24))
    k.el("module-side","module",rect((.025,1.675),(1.105,1.18)),"black",z=.4951)
    part(k,"module-face","module","W",0,((0,1650),(-495,495)),(-24,-15),views="fp")
    part(k,"pane","module","K",1,((180,1470),(-315,315)),(-15,0),role="texture",views="fp")
    part(k,"module-rear","module-back","W",3,((0,1650),(-495,495)),(-67,-58),views="fp")
    for b,l in (("leg-upper",772),("leg-lower",297)):
        part(k,b+"-right",b,"K",0,((-15,l),(-438,-362)),(-15,60))
        part(k,b+"-left",b,"K",0,((-15,l),(362,438)),(-15,60),views="fp")
def figure(k,s):
    {"50":fifty,"100":hundred,"200":two_hundred,"500":sign}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)

"""🌬️ A used flat-bed dry cooler stands high on black legs over two bearers: a long white casing over a dark combed fin strip, two open fan wells with white blades on its deck, black blanked flanges on white headers at the toned end and four black slings laid along the deck."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-dry-cooler"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["coated-sheet","aluminium-fins","galvanised-steel","copper-oxidised","primed-steel","zinc-plated-steel","coated-wire","motor-housing","aluminium-impeller","polycarbonate","pvc-cable","polyester-sling","tag-card","spruce-weathered"]
SHEET,FINS,GALV,COPPER,PRIMED,ZINC,WIRE,MOTOR,WHEEL,PLASTIC,CABLE,SLING,CARD,SPRUCE=range(14)
NOTES=text("A used flat-bed dry cooler stands high on black legs over two bearers: a long white casing over a dark combed fin strip, two open fan wells with white blades on its deck, black blanked flanges on white headers at the toned end and four black slings laid along the deck.","Ein gebrauchter Tisch-Rückkühler steht hoch auf schwarzen Füßen über zwei Kanthölzern: ein langes weißes Gehäuse über einem dunklen gekämmten Lamellenstreifen, zwei offene Ventilatorschächte mit weißen Schaufeln auf dem Deck, schwarze Blindflansche an weißen Sammlern vor der getönten Stirnseite und vier schwarze Schlingen längs auf dem Deck.")
DECISIONS=bilingual_decisions([["Toned bearers with drying cracks; black legs, foot plates and cross struts with ragged light rust at the feet; dark fin strip combed by black tapered fins that hang from the shadow of the side panel, with three white hail patches of bent slivers; white casing with a black joint, toned label ghost, black type plate, chalk number and dust runs, dark turned-away side; toned end plate with two white headers, their black shadows, black flanges with a white blank and four white bolt heads, white box with black isolator, cut cable and a white tag; open collars with dark wells, five white sickle blades, black hub, motor, four struts and one hoop; black crescent shadows on the deck; white lugs with eyes, black shackles, slings and master link.","Getönte Lagerhölzer mit Trockenrissen; schwarze Füße, Fußplatten und Querstreben mit ausgefranstem hellem Rost am Fuß; dunkler Lamellenstreifen, gekämmt von schwarzen spitzen Lamellen, die aus dem Schatten des Seitenblechs hängen, mit drei weißen Hagelstellen aus verbogenen Splittern; weißes Gehäuse mit schwarzer Fuge, getöntem Etikettenschatten, schwarzem Typenschild, Kreidenummer und Staubläufern, dunkle abgewandte Seite; getönte Stirnwand mit zwei weißen Sammlern und ihren schwarzen Schatten, schwarzen Flanschen mit weißem Blinddeckel und vier weißen Schraubenköpfen, weißem Kasten mit schwarzem Reparaturschalter, abgeschnittenem Kabel und weißem Anhänger; offene Düsen mit dunklen Schächten, je fünf weißen Sichelschaufeln, schwarzer Nabe, Motor, vier Streben und einem Ring; schwarze Schattensicheln auf dem Deck; weiße Ösen mit Auge, schwarze Schäkel, Schlingen und Aufhängeglied."],["Toned bearers, black legs and cross struts; dark fin strip with fourteen black fins and two white hail patches; white casing with joint and type plate, dark far side; toned end plate, black headers, black flanges with a white blank, white box with black isolator; open collars with dark wells, five white blades, black motor and four struts; crescent shadows; black lug blocks, slings and master link.","Getönte Lagerhölzer, schwarze Füße und Querstreben; dunkler Lamellenstreifen mit vierzehn schwarzen Lamellen und zwei weißen Hagelstellen; weißes Gehäuse mit Fuge und Typenschild, dunkle abgewandte Seite; getönte Stirnwand, schwarze Sammler, schwarze Flansche mit weißem Blinddeckel, weißer Kasten mit schwarzem Schalter; offene Düsen mit dunklen Schächten, fünf weißen Schaufeln, schwarzem Motor und vier Streben; Schattensicheln; schwarze Ösenklötze, Schlingen und Aufhängeglied."],["White bearers, black legs and cross struts; coil as the one tone with seven black fins; hollow white casing and deck, two open collars with black wells, five white blades and a black motor each; white end plate with a black manifold, two white flange discs and a white box; black crescents, lug blocks and slings.","Weiße Lagerhölzer, schwarze Füße und Querstreben; Register als der eine Ton mit sieben schwarzen Lamellen; hohles weißes Gehäuse mit Deck, zwei offene Düsen mit schwarzen Schächten, je fünf weißen Schaufeln und schwarzem Motor; weiße Stirnwand mit schwarzem Verteiler, zwei weißen Flanschscheiben und weißem Kasten; schwarze Schattensicheln, Ösenklötze und Schlingen."],["A sign: a white slab over a black coil strip, high on four black legs and two black bearers, two white drums with black openings, a black manifold with its box on the white end, four black slings.","Ein Zeichen: eine weiße Platte über schwarzem Registerstreifen, hoch auf vier schwarzen Füßen und zwei schwarzen Lagerhölzern, zwei weiße Trommeln mit schwarzen Öffnungen, ein schwarzer Verteiler mit Kasten vor der weißen Stirnseite, vier schwarze Schlingen."]],["True length, width and height; bearers, legs, coil, casing and fans keep their storeys and the free space under the coil stays open. Sheets are 20 mm thick (30 mm at 1:200), the collar wall is widened inwards, hoops and struts to the pen; slings are 30 mm at 1:200 and 50 mm at 1:500.","Wahre Länge, Breite und Höhe; Kanthölzer, Füße, Register, Gehäuse und Ventilatoren behalten ihre Geschosse, der freie Raum unter dem Register bleibt offen. Bleche sind 20 mm dick (30 mm bei 1:200), die Düsenwand ist nach innen verstärkt, Ringe und Streben auf Federbreite; Schlingen messen 30 mm bei 1:200 und 50 mm bei 1:500."],["Single fins and tubes, the partition between the fan chambers, rivets and glands; coarser scales drop rust, chalk, label ghost, cable, tag, bolts, hoops, guards, cross struts and blades step by step.","Einzelne Lamellen und Rohre, die Trennwand zwischen den Ventilatorkammern, Niete und Verschraubungen; gröbere Maßstäbe lassen Rost, Kreide, Etikettenschatten, Kabel, Anhänger, Schrauben, Ringe, Gitter, Querstreben und Schaufeln schrittweise weg."])
VOLUME_DECISIONS=DECISIONS
def clockwise(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def metres(points):
    return [(a/1000,b/1000) for a,b in points]
def slab(k,id,bone,ink,slot,x,y,z,role="body",views="efp"):
    """🧱️ One sharp box from its three spans in millimetres, with its rectangle in every view it is seen in."""
    (x0,x1),(y0,y1),(z0,z1)=[(v[0]/1000,v[1]/1000) for v in (x,y,z)]
    k.box(id,bone,SWATCH[ink],((x0+x1)/2,(y0+y1)/2,(z0+z1)/2),(x1-x0,y1-y0,z1-z0),material=M[slot],role=role)
    if "e" in views:
        k.el(id,bone,P([(x0,y0),(x1,y0),(x1,y1),(x0,y1)]),SWATCH[ink],role=role,z=-z0)
    if "f" in views:
        k.fr(id,bone,P([(z0,y0),(z1,y0),(z1,y1),(z0,y1)]),SWATCH[ink],role=role,z=x1)
    if "p" in views:
        k.pl(id,bone,P([(x0,z0),(x1,z0),(x1,z1),(x0,z1)]),SWATCH[ink],role=role,z=y1)
def mark(k,id,ink,slot,face,outline,at,proud,role="texture",bone="unit",hidden=False):
    """🔖️ A flat patch `proud` millimetres on a face: `right` and `left` with an outline (x, y), `end` with (z, y), `top` with (x, z)."""
    pts,a,b=metres(outline),at/1000,(at+(-proud if face=="right" else proud))/1000
    if k.m:
        plane,profile={"right":("side",pts),"left":("side",pts),"end":("front",[(y,z) for z,y in pts]),"top":("top",[(z,x) for x,z in pts])}[face]
        k.m.ext(id,bone,SWATCH[ink],plane,clockwise(profile),min(a,b),max(a,b),material=M[slot],role=role)
    if not hidden and face!="left":
        {"right":k.el,"end":k.fr,"top":k.pl}[face](id,bone,P(pts),SWATCH[ink],role=role,z=-b if face=="right" else b)
def rod(k,id,bone,ink,slot,axis,a,b,r,role="body",views="efp"):
    """🥖️ One round bar between two centres in millimetres along an axis."""
    rows=[(p[0]/1000,p[1]/1000,p[2]/1000,r/1000,r/1000) for p in (a,b)]
    reach=lambda i,sign:max(sign*p[i] for p in (a,b))/1000+(0 if axis=="xyz"[i] else r/1000)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=2,z=tuple(o if v in views else None for o,v in zip((reach(2,-1),reach(0,1),reach(1,1)),"efp")),material=M[slot],role=role)
def pen(k,id,bone,ink,slot,ends,role="texture",views="efp"):
    """🖌️ One tapered stroke `x,y,z,r x,y,z,r` in millimetres with its true depth in every view it is seen in."""
    (a,r),(b,t)=[(tuple(float(v)/1000 for v in sample.split(",")[:3]),float(sample.split(",")[3])/1000) for sample in ends.split()]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=tuple(o if v in views else None for o,v in zip((max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),"efp")),material=M[slot],role=role)
def round_top(cx,r,count=36):
    return [(cx+r*math.cos(math.tau*i/count),r*math.sin(math.tau*i/count)) for i in range(count)]
def turned(points):
    return clockwise([(z/1000,x/1000) for x,z in points])
def sector(cx,inner,outer,a0,a1,steps=8):
    angles=[math.radians(a0+(a1-a0)*i/steps) for i in range(steps+1)]
    return [(cx+outer*math.cos(a),outer*math.sin(a)) for a in angles]+[(cx+inner*math.cos(a),inner*math.sin(a)) for a in angles[::-1]]
def deck(k,y,hole):
    """🕳️ The deck sheet with its two round fan openings in the body."""
    if k.m:
        k.m.ext("deck","unit","white","top",turned([(60,-550),(2440,-550),(2440,550),(60,550)]),y[0]/1000,y[1]/1000,material=M[SHEET],holes=[turned(round_top(cx,hole)) for cx in (655,1845)])
    k.el("deck","unit",P(metres([(60,y[0]),(2440,y[0]),(2440,y[1]),(60,y[1])])),"white",z=.55)
    k.fr("deck","unit",P(metres([(-550,y[0]),(550,y[0]),(550,y[1]),(-550,y[1])])),"white",z=2.4395)
    k.pl("deck","unit",P(metres([(60,-550),(2440,-550),(2440,550),(60,550)])),"white",z=y[1]/1000)
def collar(k,n,cx,inner,low,floor,bed):
    """🥁️ One open collar standing through the deck and the bed of its well on the coil: rim, inside and floor."""
    c=cx/1000
    if k.m:
        k.m.ext(f"collar-{n}","unit","white","top",turned(round_top(cx,340,48)),low/1000,1.185,material=M[SHEET],holes=[turned(round_top(cx,inner,48))])
    slab(k,f"well-{n}","unit",floor,FINS,(cx-500,cx+500),bed,(-500,500),role="texture",views="")
    k.el(f"collar-{n}","unit",P([(c-.34,1.1),(c+.34,1.1),(c+.34,1.185),(c-.34,1.185)]),"white",z=.34)
    if n==2:
        k.fr("collar-2","unit",P([(-.34,1.1),(.34,1.1),(.34,1.185),(-.34,1.185)]),"white",z=c+.34)
    k.pl(f"collar-{n}","unit",E(c,0,.34,.34),"white",z=1.106)
    k.pl(f"well-{n}","unit",E(c,0,inner/1000,inner/1000),SWATCH[floor],role="texture",z=1.1062)
def crescent(k,n,cx,shift,proud):
    """🌙️ The hard shadow a collar throws ahead on the deck."""
    a,r=math.acos(shift/2/340),340
    arc=[(cx+shift+r*math.cos(t),r*math.sin(t)) for t in (-math.pi+a+(2*math.pi-2*a)*i/24 for i in range(25))]
    back=[(cx+r*math.cos(t),r*math.sin(t)) for t in (a-2*a*i/16 for i in range(1,16))]
    mark(k,f"collar-shadow-{n}","K",SHEET,"top",arc+back,1100,proud)
def flank(k,n,cx,name,a0,a1,proud):
    """🌗️ The black flank of a collar away from the light: `right` for the side elevation, `ahead` for the front."""
    pts=sector(cx,338,340+proud,a0,a1)
    if k.m:
        k.m.ext(f"collar-flank-{name}-{n}","unit","black","top",turned(pts),1.1,1.183,material=M[SHEET],role="texture")
    if name=="right":
        x0,x1=min(p[0] for p in pts)/1000,max(p[0] for p in pts[:9])/1000
        k.el(f"collar-flank-right-{n}","unit",P([(x0,1.1),(x1,1.1),(x1,1.183),(x0,1.183)]),"black",role="texture",z=.345)
    elif n==2:
        z0,z1=min(p[1] for p in pts)/1000,max(p[1] for p in pts[:9])/1000
        k.fr("collar-flank-ahead-2","unit",P([(z0,1.1),(z1,1.1),(z1,1.183),(z0,1.183)]),"black",role="texture",z=2.19)
def wheel(k,n,cx,outline,turns,y,hub=True):
    """🌀️ Five sheet blades on the fan bone, typed as radius and angle, with their black hub."""
    for i,turn in enumerate(turns):
        pts=[(cx+r*math.cos(math.radians(turn+a)),r*math.sin(math.radians(turn+a))) for r,a in outline]
        mark(k,f"fan-{n}-blade-{i+1}","W",WHEEL,"top",pts,y,5,bone=f"fan-{n}")
    if hub:
        rod(k,f"fan-{n}-hub",f"fan-{n}","K",MOTOR,"y",(cx,1052,0),(cx,1150,0),90,views="p")
def hoop(k,n,index,cx,r,half,y):
    """➰️ One guard hoop as a flat ring."""
    outer,inner=round_top(cx,r+half),round_top(cx,r-half)
    if k.m:
        k.m.ext(f"guard-{n}-hoop-{index}","unit","black","top",turned(outer),y[0]/1000,y[1]/1000,material=M[WIRE],role="texture",holes=[turned(inner)])
    k.pl(f"guard-{n}-hoop-{index}","unit",P(metres(outer+outer[:1]+inner[:1]+inner[::-1])),"black",role="texture",z=y[1]/1000)
def guard(k,n,cx,radius,offset):
    for i in range(4):
        a=math.radians(45+90*i+offset)
        pen(k,f"guard-{n}-strut-{i+1}","unit","K",WIRE,f"{cx+76*math.cos(a):.1f},{1199-radius},{76*math.sin(a):.1f},{radius} {cx+332*math.cos(a):.1f},{1199-radius},{332*math.sin(a):.1f},{radius*.7:.1f}")
def comb(k,teeth,top,root,tip,proud,shade):
    """🪮️ The fins as one black comb hanging from the shadow of the side panel, on both long faces."""
    pts=[(62,820),(2438,820),(2438,820-shade)]
    for x in teeth[::-1]:
        pts+=[(x+root/2,820-shade),(x+tip/2,602),(x-tip/2,602),(x-root/2,820-shade)]
    pts.append((62,820-shade))
    mark(k,"fins-r","K",FINS,"right",pts,-548,proud)
    mark(k,"fins-l","K",FINS,"left",pts,548,proud)
def slings(k,radius,link,segments):
    """🪢️ Four slings from the lugs along the deck and the master link, each on its own bone; a sling thicker than 20 mm and a link wire thicker than 10 mm are lifted until they lie on deck and yard."""
    up,lift=max(radius-10,0),max(link-10,0)/1000
    for name,a,b in (("rear-l",(300,1140,515),(2037.5,1110,385)),("rear-r",(300,1140,-515),(2037.5,1110,-385)),("front-l",(2200,1140,515),(558.8,1110,533)),("front-r",(2200,1140,-515),(558.8,1110,-533))):
        pen(k,f"sling-{name}-leg",f"sling-{name}","K",SLING,f"{a[0]},{a[1]+up},{a[2]},{radius} {b[0]},{b[1]+up},{b[2]},{radius}")
    for i in range(segments):
        a,b=math.tau*i/segments,math.tau*(i+1)/segments
        k.cone(f"sling-link-{i+1}","sling-link","black",(.05-.05*math.cos(a),.05*math.sin(a),lift),(.05-.05*math.cos(b),.05*math.sin(b),lift),link/1000,link/1000,z=(.386,2.13,1.121),local=True,material=M[GALV])
def bearers(k,ink):
    for name,x in (("rear",90),("front",2310)):
        slab(k,f"bearer-{name}-timber",f"bearer-{name}",ink,SPRUCE,(x,x+100),(0,100),(-550,550))
def legs(k,low,inner=490):
    for end,x in (("rear",100),("front",2320)):
        for side,z in (("l",(inner,550)),("r",(-550,-inner))):
            slab(k,f"leg-{end}-{side}","unit","K",GALV,(x,x+80),(low,600),z,views=("e" if side=="r" else "")+("f" if end=="front" else ""))
def struts(k):
    for end,x in (("rear",120),("front",2340)):
        slab(k,f"cross-strut-{end}","unit","K",GALV,(x,x+40),(300,340),(-490,490),views="f" if end=="front" else "")
def casing(k,sheet,coil,far,end,low):
    """🗄️ Coil, two side panels, two end plates: a hollow box that the deck closes but for its two openings."""
    slab(k,"coil","unit",coil,FINS,(60,2440-sheet),(600,820),(-548,548),views="e")
    slab(k,"side-panel-r","unit","W",SHEET,(60,2440-sheet),(820,low),(-550,-550+sheet),views="e")
    slab(k,"side-panel-l","unit",far,SHEET,(60,2440-sheet),(820,low),(550-sheet,550),views="")
    slab(k,"end-plate-rear","unit","W",SHEET,(60,60+sheet),(820,low),(-550+sheet,550-sheet),views="")
    slab(k,"end-plate-front","unit",end,SHEET,(2440-sheet,2440),(600,low),(-550,550),views="ef")
    slab(k,"bend-cover","unit","W",SHEET,(0,60),(600,820),(-500,500),views="ep")
def terminal(k,switch):
    slab(k,"terminal-box","unit","W",PLASTIC,(2440,2536),(880,1080),(-100,100))
    rod(k,"isolator","unit","K",PLASTIC,"x",(2536,990,0),(2542,990,0),switch,role="texture",views="f")
def fifty(k):
    bearers(k,"L")
    legs(k,112)
    struts(k)
    for end,x in (("rear",(80,200)),("front",(2300,2420))):
        for side,z in (("l",(450,550)),("r",(-550,-450))):
            slab(k,f"foot-{end}-{side}","unit","K",GALV,x,(100,112),z,views=("e" if side=="r" else "")+("f" if end=="front" else ""))
    for id,face,at,pts in (("rust-rear","right",-550,[(104,114),(174,114),(170,176),(160,150),(148,214),(136,162),(122,190),(112,140)]),("rust-front","right",-550,[(2326,114),(2394,114),(2390,146),(2376,138),(2364,186),(2350,150),(2336,228),(2330,150)]),("rust-end-r","end",2400,[(-546,114),(-496,114),(-498,150),(-508,142),(-518,206),(-530,150),(-542,172)]),("rust-end-l","end",2400,[(494,114),(546,114),(544,196),(534,152),(522,164),(510,138),(498,150)])):
        mark(k,id,"L",GALV,face,pts,at,2)
    pen(k,"crack-rear","bearer-rear","K",SPRUCE,"112,84,-551,5 156,38,-551,0",views="e")
    pen(k,"crack-front","bearer-front","K",SPRUCE,"2376,88,-551,5 2338,30,-551,0",views="e")
    pen(k,"grain-1","bearer-front","K",SPRUCE,"2411,64,-430,5 2411,54,-90,0",views="f")
    pen(k,"grain-2","bearer-front","K",SPRUCE,"2411,34,400,5 2411,46,40,0",views="f")
    casing(k,20,"D","D","L",1080)
    comb(k,(128,206,288,364,446,524,604,686,762,844,926,1002,1084,1166,1242,1324,1404,1484,1562,1644,1726,1802,1884,1962,2044,2124,2204,2286,2366),820,16,9,4,20)
    for n,(pts,bent) in enumerate(((([(540,740),(588,762),(640,744),(700,766),(742,728),(720,690),(752,660),(690,640),(640,662),(584,634),(556,668),(524,696)]),((570,742,612,664),(626,738,650,672),(668,752,708,652))),(([(1430,716),(1486,734),(1536,710),(1600,726),(1622,684),(1584,650),(1530,664),(1476,636),(1440,668)]),((1466,716,1500,652),(1524,704,1556,664),(1572,714,1590,662))),(([(2060,772),(2112,752),(2168,778),(2214,740),(2196,706),(2150,712),(2098,692),(2072,722)]),((2096,752,2122,706),(2146,762,2178,716))))):
        mark(k,f"hail-{n+1}","W",FINS,"right",pts,-552,2)
        for i,(x0,y0,x1,y1) in enumerate(bent):
            pen(k,f"hail-{n+1}-fin-{i+1}","unit","K",FINS,f"{x0},{y0},-554,8 {x1},{y1},-554,0",views="e")
    mark(k,"panel-joint","K",SHEET,"right",[(1244,822),(1256,822),(1256,1078),(1244,1078)],-550,2)
    mark(k,"label-ghost","L",SHEET,"right",[(300,900),(610,900),(610,1020),(300,1020)],-550,2)
    mark(k,"type-plate","K",SHEET,"right",[(2080,880),(2250,880),(2250,980),(2080,980)],-550,2)
    for i,(y,x) in enumerate(((952,2226),(926,2200),(900,2160))):
        mark(k,f"type-line-{i+1}","W",SHEET,"right",[(2098,y),(x,y),(x,y+11),(2098,y+11)],-552,2)
    for i,(x0,y0,r0,x1,y1,r1) in enumerate(((1420,900,4,1452,1010,7),(1452,1010,7,1484,908,5),(1484,908,5,1518,1012,7),(1518,1012,7,1546,904,4),(1580,950,8,1668,962,0),(1700,1010,7,1684,904,0))):
        pen(k,f"chalk-{i+1}","unit","K",SHEET,f"{x0},{y0},-551,{r0} {x1},{y1},-551,{r1}",views="e")
    for i,(x,low,r) in enumerate(((210,960,8),(700,985,7),(742,1030,6),(1130,940,8),(1172,1010,6),(1830,970,8),(1872,1035,6),(2330,950,8))):
        pen(k,f"dust-run-{i+1}","unit","K",SHEET,f"{x},1072,-551,{r} {x+4},{low},-551,0",views="e")
    deck(k,(1080,1100),330)
    mark(k,"deck-joint","K",SHEET,"top",[(1244,-548),(1256,-548),(1256,548),(1244,548)],1100,2)
    for i,(x0,z0,x1,z1) in enumerate(((1066,-440,1136,-340),(1100,-452,1186,-328),(1140,-446,1196,-366))):
        pen(k,f"scratch-{i+1}","unit","K",SHEET,f"{x0},1102,{z0},7 {x1},1102,{z1},0",views="p")
    for n,cx,turns in ((1,655,(10,82,154,226,298)),(2,1845,(46,118,190,262,334))):
        crescent(k,n,cx,44,3)
        collar(k,n,cx,312,1040,"D",(820,826))
        flank(k,n,cx,"right",-66,-28,3)
        flank(k,n,cx,"ahead",28,66,3)
        wheel(k,n,cx,((84,-28),(200,-24),(284,-16),(302,2),(292,18),(204,20),(84,28)),turns,1108)
        rod(k,f"motor-{n}","unit","K",MOTOR,"y",(cx,1150,0),(cx,1200,0),80,views="efp" if n==2 else "ep")
        guard(k,n,cx,6,0)
        hoop(k,n,1,cx,205,5,(1184,1194))
    for name,y,w in (("inlet",765,300),("outlet",655,-300)):
        for i,z in enumerate((-400,-200,0,200,400)):
            rod(k,f"tubes-{name}-{i+1}","unit","K",COPPER,"x",(2440,y,z),(2462,y,z),10,role="texture",views="ep")
        rod(k,f"header-{name}","unit","W",COPPER,"z",(2480,y,-450),(2480,y,450),27)
        rod(k,f"stub-{name}","unit","W",COPPER,"x",(2480,y,w),(2556,y,w),30,views="ep")
        rod(k,f"flange-{name}","unit","K",PRIMED,"x",(2556,y,w),(2590,y,w),82.5)
        rod(k,f"flange-{name}-blank","unit","W",PRIMED,"x",(2590,y,w),(2596,y,w),34,role="texture")
        for i,(dy,dz) in enumerate(((44,44),(44,-44),(-44,-44),(-44,44))):
            rod(k,f"flange-{name}-bolt-{i+1}","unit","W",ZINC,"x",(2590,y+dy,w+dz),(2600,y+dy,w+dz),14,role="texture",views="efp")
    mark(k,"header-shadow-inlet","K",SHEET,"end",[(-450,716),(462,716),(462,738),(-450,738)],2440,3)
    mark(k,"header-shadow-outlet","K",SHEET,"end",[(-450,606),(462,606),(462,628),(-450,628)],2440,3)
    mark(k,"box-shadow","K",SHEET,"end",[(-92,852),(124,852),(124,1070),(100,1070),(100,880),(-92,880)],2440,3)
    terminal(k,32)
    mark(k,"isolator-bar","W",PLASTIC,"end",[(-22,976),(-14,968),(22,1004),(14,1012)],2542,3)
    pen(k,"cable-tail","unit","K",CABLE,"2490,884,50,9 2500,818,62,9")
    slab(k,"exchange-tag","unit","W",CARD,(2508,2512),(632,704),(386,458),views="f")
    mark(k,"tag-line","K",CARD,"end",[(398,660),(446,660),(446,672),(398,672)],2512,2)
    pen(k,"tag-string","unit","K",CARD,"2510,704,422,5 2509,764,414,5")
    for end,x in (("rear",300),("front",2200)):
        for side,z in (("l",515),("r",-515)):
            outline=[(x-35,1100),(x+35,1100),(x+35,1150),(x+20,1170),(x-20,1170),(x-35,1150)]
            if k.m:
                k.m.ext(f"lug-{end}-{side}","unit","white","side",clockwise(metres(outline)),(z-6)/1000,(z+6)/1000,material=M[GALV],holes=[clockwise([((x+13*math.cos(math.tau*i/12))/1000,(1140+13*math.sin(math.tau*i/12))/1000) for i in range(12)])])
            if side=="r":
                k.el(f"lug-{end}-r","unit",P(metres(outline)),"white",z=.521)
                k.el(f"lug-eye-{end}-r","unit",E(x/1000,1.14,.013,.013),"black",role="texture",z=.5212)
            if end=="front":
                k.fr(f"lug-front-{side}","unit",P(metres([(z-6,1100),(z+6,1100),(z+6,1170),(z-6,1170)])),"white",z=2.235)
            k.pl(f"lug-{end}-{side}","unit",P(metres([(x-35,z-6),(x+35,z-6),(x+35,z+6),(x-35,z+6)])),"white",z=1.17)
            for i,w in enumerate((-20,20)):
                k.cone(f"sling-{end}-{side}-shackle-{i+1}",f"sling-{end}-{side}","black",(-.004,0,w/1000),(.056,0,w/2000),.008,.008,z=(.021-z/1000,x/1000+.06,1.151),local=True,material=M[GALV])
            k.cone(f"sling-{end}-{side}-pin",f"sling-{end}-{side}","black",(0,0,-.03),(0,0,.03),.009,.009,z=(.03-z/1000,x/1000+.01,1.15),local=True,material=M[GALV])
    slings(k,10,8,8)
def hundred(k):
    bearers(k,"L")
    legs(k,100)
    struts(k)
    casing(k,20,"D","D","L",1080)
    comb(k,(160,324,492,656,824,988,1156,1324,1490,1656,1822,1988,2154,2320),820,28,20,6,30)
    for n,(pts,bent) in enumerate(((([(560,752),(650,772),(770,748),(800,690),(742,640),(640,658),(540,664)]),(610,744,680,664)),(([(1870,742),(1960,762),(2080,736),(2094,674),(2000,644),(1900,662)]),(1934,740,2010,664)))):
        mark(k,f"hail-{n+1}","W",FINS,"right",pts,-554,4)
        pen(k,f"hail-{n+1}-fin","unit","K",FINS,f"{bent[0]},{bent[1]},-558,12 {bent[2]},{bent[3]},-558,2",views="e")
    mark(k,"panel-joint","K",SHEET,"right",[(1240,822),(1260,822),(1260,1078),(1240,1078)],-550,4)
    mark(k,"type-plate","K",SHEET,"right",[(2060,890),(2240,890),(2240,980),(2060,980)],-550,4)
    pen(k,"dust-run-1","unit","K",SHEET,"340,1070,-552,12 348,920,-552,0",views="e")
    pen(k,"dust-run-2","unit","K",SHEET,"1560,1070,-552,12 1568,950,-552,0",views="e")
    deck(k,(1080,1100),325)
    mark(k,"deck-joint","K",SHEET,"top",[(1240,-546),(1260,-546),(1260,546),(1240,546)],1100,3)
    for n,cx,turns in ((1,655,(10,82,154,226,298)),(2,1845,(46,118,190,262,334))):
        crescent(k,n,cx,56,4)
        collar(k,n,cx,305,1040,"D",(820,828))
        flank(k,n,cx,"right",-62,-24,5)
        flank(k,n,cx,"ahead",24,62,5)
        wheel(k,n,cx,((84,-30),(270,-20),(296,4),(270,24),(84,30)),turns,1108)
        rod(k,f"motor-{n}","unit","K",MOTOR,"y",(cx,1150,0),(cx,1200,0),82,views="efp" if n==2 else "ep")
        guard(k,n,cx,10,0)
    for name,y,w in (("inlet",768,300),("outlet",652,-300)):
        rod(k,f"header-{name}","unit","K",COPPER,"z",(2467,y,-450),(2467,y,450),27)
        rod(k,f"stub-{name}","unit","K",COPPER,"x",(2467,y,w),(2560,y,w),30,views="ep")
        rod(k,f"flange-{name}","unit","K",PRIMED,"x",(2560,y,w),(2594,y,w),82.5)
        rod(k,f"flange-{name}-blank","unit","W",PRIMED,"x",(2594,y,w),(2600,y,w),46,role="texture")
    terminal(k,40)
    for end,x in (("rear",300),("front",2200)):
        for side,z in (("l",515),("r",-515)):
            slab(k,f"lug-{end}-{side}","unit","K",GALV,(x-35,x+35),(1100,1170),(z-10,z+10),views=("e" if side=="r" else "")+("f" if end=="front" else "")+"p")
    slings(k,10,11,6)
def two_hundred(k):
    bearers(k,"W")
    legs(k,100)
    struts(k)
    casing(k,30,"D","W","W",1070)
    comb(k,(250,560,880,1200,1520,1840,2160),820,52,42,10,40)
    deck(k,(1070,1100),320)
    for n,cx,turns in ((1,655,(18,90,162,234,306)),(2,1845,(54,126,198,270,342))):
        crescent(k,n,cx,80,8)
        collar(k,n,cx,295,1070,"K",(820,840))
        wheel(k,n,cx,((60,-50),(268,-19),(284,4),(262,20),(60,50)),turns,1120,hub=False)
        rod(k,f"motor-{n}","unit","K",MOTOR,"y",(cx,1140,0),(cx,1200,0),84,views="efp" if n==2 else "ep")
    slab(k,"manifold","unit","K",COPPER,(2440,2520),(620,800),(-450,450))
    for name,y,w in (("inlet",765,300),("outlet",655,-300)):
        rod(k,f"flange-{name}","unit","W",PRIMED,"x",(2520,y,w),(2600,y,w),82.5)
    slab(k,"terminal-box","unit","W",PLASTIC,(2440,2540),(880,1080),(-100,100))
    for end,x in (("rear",300),("front",2200)):
        for side,z in (("l",515),("r",-515)):
            slab(k,f"lug-{end}-{side}","unit","K",GALV,(x-35,x+35),(1100,1170),(z-20,z+20),views=("e" if side=="r" else "")+("f" if end=="front" else "")+"p")
    slings(k,15,20,4)
def five_hundred(k):
    bearers(k,"K")
    legs(k,100,470)
    slab(k,"coil","unit","K",FINS,(0,2400),(600,820),(-550,550),views="e")
    slab(k,"casing","unit","W",SHEET,(0,2440),(820,1100),(-550,550))
    slab(k,"end-plate-front","unit","W",SHEET,(2400,2440),(600,820),(-550,550),views="ef")
    for n,cx in ((1,655),(2,1845)):
        rod(k,f"fan-drum-{n}","unit","W",WIRE,"y",(cx,1100,0),(cx,1196,0),340,views="efp" if n==2 else "ep")
        rod(k,f"fan-opening-{n}","unit","K",MOTOR,"y",(cx,1196,0),(cx,1200,0),230,role="texture",views="p")
    slab(k,"manifold","unit","K",COPPER,(2440,2600),(620,800),(-450,450))
    slab(k,"terminal-box","unit","K",PLASTIC,(2440,2600),(800,1080),(-100,100))
    slings(k,25,0,0)
    k.cone("sling-link-ring","sling-link","black",(0,0,.015),(.1,0,.015),.025,.025,z=(.36,2.14,1.135),local=True,material=M[GALV])
def figure(k,s):
    {"50":fifty,"100":hundred,"200":two_hundred,"500":five_hundred}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)

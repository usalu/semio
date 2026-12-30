"""🥬️ A home-built larch plank bed, bowed between its corner posts under a white mitred cap: black soil with white lettuce rosettes, two spiky kale plants over black lower leaves beside a stake, black chive blades, a thyme cushion and nasturtium discs creeping onto the east cap."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-raised-garden-bed"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-23"
M=["larch-weathered","larch-fresh","soil-moist","woody-fill","leaf-green"]
NOTES=text("A home-built larch plank bed, bowed between its corner posts under a white mitred cap: black soil with white lettuce rosettes, two spiky kale plants over black lower leaves beside a stake, black chive blades, a thyme cushion and nasturtium discs creeping onto the east cap.","Ein selbst gebautes Lärchenhochbeet, zwischen den Eckpfosten ausgebaucht, unter weißem Gehrungsdeckel: schwarze Erde mit weißen Salatrosetten, zwei spitze Grünkohlpflanzen über schwarzen unteren Blättern neben einem Stab, schwarze Schnittlauchhalme, ein Thymianpolster und Kapuzinerkresse, die auf den östlichen Deckel kriecht.")
DECISIONS=bilingual_decisions([["White planks on the light sides, toned ones ahead and dark ones behind, with black joints and a black line under the white mitred cap; the fresh top board as the other ink, the bow plank by plank, the opened mitre, the polished stretch as a tone, the splash zone as a jagged dark band, checks as tapered strokes; lettuces as rosettes of round leaves over a black underside with the gap and its stump, kale as white blades over black lower leaves, chives as black strokes, thyme as a cushion, nasturtium as discs on black vines.","Weiße Bohlen auf den Lichtseiten, getönte vorn und dunkle hinten, mit schwarzen Fugen und einer schwarzen Linie unter dem weißen Gehrungsdeckel; das frische oberste Brett in der Gegenfarbe, der Bauch Bohle für Bohle, die offene Gehrung, die polierte Stelle als Ton, die Spritzzone als gezacktes dunkles Band, Risse als spitze Striche; Salate als Rosetten runder Blätter über schwarzer Unterseite mit der Lücke und ihrem Strunk, Grünkohl als weiße Blätter über schwarzen unteren, Schnittlauch als schwarze Striche, Thymian als Polster, Kapuzinerkresse als Scheiben an schwarzen Ranken."],["Single planks with wider joints, the cap edge as a black stroke under white top boards, fresh board, bow, polished stretch and splash band; lettuces of three leaves, kale of four blades over two black ones, three chive strokes, two thyme lobes, three nasturtium discs.","Einzelne Bohlen mit breiteren Fugen, die Deckelkante als schwarzer Strich unter weißen Deckbrettern, frisches Brett, Bauch, polierte Stelle und Spritzband; Salate aus drei Blättern, Grünkohl aus vier Blättern über zwei schwarzen, drei Schnittlauchstriche, zwei Thymianlappen, drei Kresseblätter."],["White light walls and black shadow walls under a black cap edge with a white top, the fresh course as the one tone, one bow; lettuces as white domes on black soil, kale as two white stars over black undersides, chives as two black spikes, the nasturtium as the local black on the cap.","Weiße Lichtwände und schwarze Schattenwände unter schwarzer Deckelkante mit weißer Oberseite, die frische Lage als einziger Ton, ein Bauch; Salate als weiße Kuppen auf schwarzer Erde, Grünkohl als zwei weiße Sterne über schwarzen Unterseiten, Schnittlauch als zwei schwarze Spitzen, die Kresse als lokales Schwarz auf dem Deckel."],["A sign: white box with a black shadow side, a broad white rim around black soil, two white salad masses, one kale star with its toned far side over a black underside, one black chive spike, one white cushion.","Ein Zeichen: weißer Kasten mit schwarzer Schattenseite, breiter weißer Rand um schwarze Erde, zwei weiße Salatmassen, ein Grünkohlstern mit getönter abgewandter Seite über schwarzer Unterseite, eine schwarze Schnittlauchspitze, ein weißes Polster."]],["True 2.04 by 1.04 m cap at 0.79 m over five 150 mm planks between 90 mm posts; the south wall bows 40 mm at the third plank; the kale reaches 1.14 m with its stake, the lettuces barely pass the rim.","Wahrer Deckel 2,04 auf 1,04 m in 0,79 m Höhe über fünf 150-mm-Bohlen zwischen 90-mm-Pfosten; die Südwand baucht an der dritten Bohle 40 mm aus; der Grünkohl reicht mit Stab auf 1,14 m, die Salate kaum über den Rand."],["Screws, membrane and vole mesh, leaf veins, the bow of the bottom plank; the woody fill stays hidden.","Schrauben, Folie und Wühlmausgitter, Blattadern, der Bauch der untersten Bohle; die Holzfüllung bleibt verborgen."])
VOLUME_DECISIONS=DECISIONS
OUTER=(-20,2020,520)
INNER=(130,1870,370)
SOUTH_BOW={"50":(0,24,40,22,8),"100":(0,25,40,20,0)}
NORTH_BOW={"50":(0,16,25,14,5),"100":(0,15,25,15,0)}
LETTUCES=(("a1",300,-200,1.0,10),("a2",310,10,0.92,40),("b1",660,-210,0.95,25),("b2",650,0,1.05,55),("b3",670,210,0.9,5))
def part(k,id,bone,ink,axis,slot,rows,exp=2,role="body"):
    """🥖️ One loft typed in rest-pose millimetres `(x, y, z, half, half)`, painted in the side elevation as it is seen from the right."""
    rows=[(x/1000,y/1000+k.lift[1],z/1000,r/1000,t/1000) for x,y,z,r,t in rows]
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1),reach(0,1),reach(1,1)),material=M[slot],role=role)
def mark(k,id,bone,ink,slot,a,b,r,views="efp",role="texture"):
    """🖌️ A tapered stroke from `a` (radius r) to the tip `b` in millimetres, drawn in the named views."""
    a,b=[(p[0]/1000,p[1]/1000+k.lift[1],p[2]/1000) for p in (a,b)]
    r=r/1000
    order=(max(r-a[2],-b[2])+0.001,max(a[0]+r,b[0])+0.001,max(a[1]+r,b[1])+0.001)
    k.cone(id,bone,SWATCH[ink],a,b,r,0.0,z=tuple(v if view in views else None for v,view in zip(order,"efp")),material=M[slot],role=role)
def clockwise(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def prism(k,id,bone,ink,slot,outline,y0,y1,views="efp",role="body"):
    """🪚️ A board standing on its plan outline `(x, z)` in millimetres between two heights: one extrusion in the body, one polygon per named view."""
    pts=[(x/1000,z/1000) for x,z in outline]
    y0,y1=y0/1000,y1/1000
    xs,zs=[p[0] for p in pts],[p[1] for p in pts]
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],"top",clockwise([(z,x) for x,z in pts]),y0,y1,material=M[slot],role=role)
    lift=k.lift[1]
    if "e" in views:
        k.el(id,bone,P([(min(xs),y0+lift),(max(xs),y0+lift),(max(xs),y1+lift),(min(xs),y1+lift)]),SWATCH[ink],role=role,z=-min(zs))
    if "f" in views:
        k.fr(id,bone,P([(min(zs),y0+lift),(max(zs),y0+lift),(max(zs),y1+lift),(min(zs),y1+lift)]),SWATCH[ink],role=role,z=max(xs))
    if "p" in views:
        k.pl(id,bone,P(pts),SWATCH[ink],role=role,z=y1+lift)
def rect(x0,x1,z0,z1):
    return [(x0,z0),(x1,z0),(x1,z1),(x0,z1)]
def ring(k,id,ink,slot,y0,y1,inner=INNER,gap=0,opened=0,views=("efp","efp","efp","efp")):
    """🖼️ The four mitred boards of the cap: south, east, north, west; `gap` opens every mitre, `opened` the south-east one further."""
    a,b,c=OUTER
    d,e,f=inner
    g=gap*0.7
    prism(k,id+"-south","frame",ink,slot,[(a+g,-c),(b-g-opened,-c),(e-g-opened/3,-f),(d+g,-f)],y0,y1,views[0])
    prism(k,id+"-east","frame",ink,slot,[(b,-c+g),(b,c-g),(e,f-g),(e,-f+g)],y0,y1,views[1])
    prism(k,id+"-north","frame",ink,slot,[(a+g,c),(b-g,c),(e-g,f),(d+g,f)],y0,y1,views[2])
    prism(k,id+"-west","frame",ink,slot,[(a,-c+g),(d,-f+g),(d,f-g),(a,c-g)],y0,y1,views[3])
def bowed(sign,bow):
    return [(100,sign*450),(100,sign*490),(500,sign*(490+0.8*bow)),(1000,sign*(490+bow)),(1500,sign*(490+0.8*bow)),(1900,sign*490),(1900,sign*450)]
def box_fine(k,s):
    j=10 if s=="50" else 20
    top=750-j/2
    prism(k,"core","frame","K",0,rect(15,1985,-485,485),0,610)
    prism(k,"fill","fill","K",3,rect(60,1940,-440,440),20,300)
    prism(k,"soil","soil","K",2,rect(50,1950,-450,450),550,730)
    for id,x,z,ink in (("post-sw",0,-500,"W"),("post-se",1910,-500,"W"),("post-nw",0,410,"W"),("post-ne",1910,410,"K")):
        prism(k,id,"frame",ink,0,rect(x,x+90,z,z+90),0,top)
    for i in range(5):
        lo,hi=150*i+(j/2 if i else 0),150*(i+1)-j/2
        prism(k,f"plank-south-{i}","frame","L" if i==4 else "W",1 if i==4 else 0,bowed(-1,SOUTH_BOW[s][i]),lo,hi)
        prism(k,f"plank-north-{i}","frame","D",0,bowed(1,NORTH_BOW[s][i]),lo,hi)
        prism(k,f"plank-west-{i}","frame","W",0,rect(10,50,-400,400),lo,hi)
        prism(k,f"plank-east-{i}","frame","L",0,rect(1950,1990,-400,400),lo,hi)
    if s=="50":
        ring(k,"cap-shadow","K",0,top,755)
        ring(k,"cap","W",0,755,790,gap=10,opened=14)
    else:
        ring(k,"cap-edge","K",0,top,784)
        ring(k,"cap","W",0,784,790,gap=20,opened=16)
    prism(k,"polished","frame","L",0,[(780,-440),(900,-500),(1200,-506),(1320,-450),(1150,-395),(920,-390)],790,792,views="p",role="texture")
    splash=[(0.1,0),(1.9,0),(1.9,0.05),(1.72,0.085),(1.6,0.04),(1.38,0.11),(1.2,0.05),(1.0,0.095),(0.82,0.045),(0.62,0.12),(0.45,0.05),(0.28,0.09),(0.1,0.04)] if s=="50" else [(0.1,0),(1.9,0),(1.9,0.05),(1.6,0.1),(1.3,0.04),(1.0,0.11),(0.7,0.04),(0.4,0.1),(0.1,0.04)]
    if k.m:
        k.m.ext("splash-south","frame","tone-dark","side",clockwise(splash),-0.492,-0.49,material=M[0],role="texture")
    k.el("splash-south","frame",P(splash),"tone-dark",role="texture",z=0.492)
    if s=="50":
        wet=[(0,-0.4),(0,0.4),(0.05,0.4),(0.1,0.22),(0.04,0.1),(0.09,-0.05),(0.045,-0.2),(0.11,-0.3),(0.05,-0.4)]
        if k.m:
            k.m.ext("splash-east","frame","tone-dark","front",clockwise(wet),1.99,1.992,material=M[0],role="texture")
        k.fr("splash-east","frame",P([(z,y) for y,z in wet]),"tone-dark",role="texture",z=1.992)
        mark(k,"check-south-0","frame","K",0,(880,232,-509),(1260,224,-510),5,"e")
        mark(k,"check-south-1","frame","K",0,(1040,382,-530),(1560,372,-522),5,"e")
        mark(k,"check-south-2","frame","K",0,(420,528,-506),(800,536,-510),5,"e")
        mark(k,"check-south-3","frame","K",0,(1250,70,-490),(1700,78,-490),5,"e")
        mark(k,"check-east-0","frame","K",0,(1990,300,-260),(1990,290,120),5,"f")
        mark(k,"check-east-1","frame","K",0,(1990,545,310),(1990,536,-40),5,"f")
        mark(k,"check-north-0","frame","K",0,(700,380,515),(1300,372,515),5,"")
        mark(k,"furrow-0","soil","W",2,(880,731,330),(1040,731,300),9,"p")
        mark(k,"furrow-1","soil","W",2,(1420,731,-60),(1570,731,-95),9,"p")
    else:
        mark(k,"check-south-0","frame","K",0,(1040,382,-528),(1600,370,-520),10,"e")
        mark(k,"check-south-1","frame","K",0,(380,232,-502),(820,222,-510),10,"e")
def box_coarse(k,s):
    if s=="200":
        prism(k,"core","frame","K",0,rect(0,2000,-500,500),0,710)
        prism(k,"fill","fill","K",3,rect(60,1940,-440,440),20,300)
        prism(k,"soil","soil","K",2,rect(50,1950,-450,450),600,730)
        wrap=[(0,-500),(0,-510),(1000,-530),(2012,-510),(2012,-410),(2000,-410),(2000,-500)]
        prism(k,"wall-south","frame","W",0,wrap,0,600)
        prism(k,"plank-south-4","frame","L",1,wrap,600,710)
        prism(k,"wall-west","frame","W",0,rect(-12,0,-510,500),0,710)
        prism(k,"post-ne","frame","W",0,rect(2000,2012,410,500),0,710)
        ring(k,"cap-edge","K",0,710,780)
        ring(k,"cap","W",0,780,790)
    else:
        prism(k,"core","frame","K",0,rect(0,2020,-500,520),0,690,views="f")
        prism(k,"soil","soil","K",2,rect(160,1840,-340,340),500,730,views="p")
        prism(k,"wall-south","frame","W",0,[(-20,-520),(2020,-520),(2020,-340),(2000,-340),(2000,-500),(-20,-500)],0,690,views="ef")
        prism(k,"wall-west","frame","W",0,rect(-20,0,-500,520),0,690,views="")
        if k.m:
            k.m.ext("cap","frame","white","top",clockwise([(-0.52,-0.02),(0.52,-0.02),(0.52,2.02),(-0.52,2.02)]),0.69,0.79,holes=[clockwise([(-0.34,0.16),(0.34,0.16),(0.34,1.84),(-0.34,1.84)])],material=M[0])
        k.el("cap","frame",P([(-0.02,0.69),(2.02,0.69),(2.02,0.79),(-0.02,0.79)]),"white",z=0.52)
        k.fr("cap","frame",P([(-0.52,0.69),(0.52,0.69),(0.52,0.79),(-0.52,0.79)]),"white",z=2.02)
        k.pl("cap","frame",P([(-0.02,-0.52),(2.02,-0.52),(2.02,0.52),(-0.02,0.52)]),"white",z=0.7)
PEN={"50":8,"100":14,"200":18,"500":25}
ROUND=((-0.97,0.243),(-0.8,0.6),(-0.45,0.893),(0,1),(0.45,0.893),(0.8,0.6),(0.97,0.243))
def mass(k,s,id,ink,lobes,spikes=(),shade=()):
    """☁️ One lobed mass: round lobes `(x, y, z, half x, half y, half z)` (the `shade` ones toned) and black spikes `(root, tip, radius)` in millimetres. The body gets one ellipsoid per lobe; the drawing gets every lobe twice without a key line, full size in black underneath and a pen width smaller in its ink on top, so the mass shows one common outline with sharp cusps between the bumps and no lobe shows a line of its own."""
    lift=k.lift[1]
    every=[(ink,l) for l in lobes]+[("L",l) for l in shade]
    order=[max(v) for v in zip(*[((rz-z)/1000,(x+rx)/1000,(y+ry)/1000+lift) for _,(x,y,z,rx,ry,rz) in every])] if every else None
    for i,(tone,(x,y,z,rx,ry,rz)) in enumerate(every):
        k.ball(f"{id}-{i+1}","plants",SWATCH[tone],(x/1000,y/1000+lift,z/1000),(rx/1000,ry/1000,rz/1000),material=M[4])
        rows=lambda g:[(x/1000,(y+f*(ry-g))/1000+lift,z/1000,w*(rx-g)/1000,w*(rz-g)/1000) for f,w in ROUND]
        if tone!="K":
            k.loft(f"{id}-{i+1}-edge","plants","black","y",rows(0),e=2,z=tuple(v-0.0006 for v in order),role="texture",d3=False,material=M[4])
        k.loft(f"{id}-{i+1}","plants",SWATCH[tone],"y",rows(0 if tone=="K" else PEN[s]),e=2,z=tuple(v+0.00001*i for v in order),role="texture",d3=False,material=M[4])
    for i,(a,b,r) in enumerate(spikes):
        mark(k,f"{id}-spike-{i+1}","plants","K",4,a,b,r,role="body")
def star(root,tips,r):
    return [(root,tip,r) for tip in tips]
def lettuce(k,s,tag,cx,cz,f,turn):
    fine=s=="50"
    rise=(0,10,4,12,6) if fine else (0,10,5)
    n=len(rise)
    out,size,high=(62,46,30) if fine else (45,60,32)
    light,shade=[],[]
    for i,up in enumerate(rise):
        a=math.radians(turn+360/n*i)
        lobe=(cx+out*f*math.cos(a),(788 if fine else 792)+up,cz+out*f*math.sin(a),size*f,high,size*f)
        (shade if i==min(range(n),key=lambda j:abs((turn+360/n*j-45+180)%360-180)) else light).append(lobe)
    light.append((cx,812,cz,42*f,36,42*f) if fine else (cx,815,cz,50*f,34,50*f))
    mass(k,s,f"lettuce-{tag}","W",light,star((cx,760,cz),[(cx+(120 if fine else 125)*f*math.cos(math.radians(turn+180/n+360/n*i)),740,cz+(120 if fine else 125)*f*math.sin(math.radians(turn+180/n+360/n*i))) for i in range(n)],20 if fine else 24),shade)
KALE={"50":(
    ("kale-1-leaf-west","W","x",[(1100,985,-155,6,14),(960,1075,-165,20,50),(840,1030,-170,3,5)]),
    ("kale-1-leaf-east","L","x",[(1125,985,-152,6,14),(1260,1060,-140,20,48),(1375,1000,-135,3,5)]),
    ("kale-1-leaf-south","W","z",[(1110,985,-165,14,6),(1100,1050,-290,46,20),(1090,990,-385,5,3)]),
    ("kale-1-leaf-north","L","z",[(1112,985,-145,14,6),(1125,1065,-30,46,20),(1135,1010,70,5,3)]),
    ("kale-1-leaf-up-west","W","x",[(1105,990,-150,6,12),(1030,1100,-120,20,40),(975,1135,-100,3,5)]),
    ("kale-1-leaf-up-east","W","x",[(1118,990,-160,6,12),(1185,1090,-200,20,40),(1240,1120,-225,3,5)]),
    ("kale-1-low-west","K","x",[(1095,900,-158,6,12),(980,930,-190,18,42),(880,860,-210,3,5)]),
    ("kale-1-low-east","K","x",[(1120,900,-155,6,12),(1240,925,-120,18,42),(1330,850,-100,3,5)]),
    ("kale-1-low-north","K","z",[(1108,900,-150,12,6),(1095,935,-40,42,18),(1085,870,40,5,3)]),
    ("kale-2-leaf-west","W","x",[(1218,900,178,6,13),(1090,975,200,20,44),(990,930,215,3,5)]),
    ("kale-2-leaf-east","L","x",[(1235,900,178,6,13),(1350,965,165,20,44),(1450,905,160,3,5)]),
    ("kale-2-leaf-south","W","z",[(1226,900,170,13,6),(1240,970,60,42,20),(1250,915,-30,5,3)]),
    ("kale-2-leaf-north","L","z",[(1226,900,186,13,6),(1215,960,300,42,20),(1210,900,390,5,3)]),
    ("kale-2-leaf-up","W","x",[(1222,905,180,6,11),(1160,1000,150,20,36),(1115,1035,135,3,5)]),
    ("kale-2-low-west","K","x",[(1215,830,180,6,11),(1110,855,230,18,38),(1030,800,250,3,5)]),
    ("kale-2-low-east","K","x",[(1240,830,176,6,11),(1340,850,210,18,38),(1420,795,225,3,5)])),
"100":(
    ("kale-1-leaf-west","W","x",[(1100,985,-155,10,20),(960,1080,-165,30,62),(835,1030,-170,5,10)]),
    ("kale-1-leaf-east","L","x",[(1125,985,-152,10,20),(1260,1065,-140,30,60),(1380,1000,-135,5,10)]),
    ("kale-1-leaf-south","W","z",[(1110,985,-165,20,10),(1100,1055,-290,58,30),(1090,990,-390,10,5)]),
    ("kale-1-leaf-up","W","x",[(1105,990,-150,10,18),(1040,1095,-120,30,52),(985,1132,-100,5,10)]),
    ("kale-1-low-west","K","x",[(1095,900,-158,10,18),(980,930,-190,30,52),(875,860,-210,5,10)]),
    ("kale-1-low-east","K","x",[(1120,900,-155,10,18),(1240,925,-120,30,52),(1335,850,-100,5,10)]),
    ("kale-2-leaf-west","W","x",[(1218,900,178,10,18),(1090,975,200,30,56),(985,930,215,5,10)]),
    ("kale-2-leaf-east","L","x",[(1235,900,178,10,18),(1350,965,165,30,56),(1455,905,160,5,10)]),
    ("kale-2-leaf-south","W","z",[(1226,900,170,18,10),(1240,975,60,54,30),(1250,915,-35,10,5)]),
    ("kale-2-low-north","K","z",[(1226,835,186,16,10),(1215,860,300,50,30),(1210,800,395,10,5)]))}
def plants_fine(k,s):
    fine=s=="50"
    for tag,cx,cz,f,turn in LETTUCES:
        lettuce(k,s,tag,cx,cz,f,turn)
    r=8 if fine else 12
    part(k,"kale-1-stem","plants","K","y",4,[(1100,730,-160,r,r),(1113,990,-153,r,r)])
    part(k,"kale-2-stem","plants","K","y",4,[(1240,730,190,r,r),(1226,905,178,r,r)])
    for id,ink,axis,rows in KALE[s]:
        part(k,id,"plants",ink,axis,4,rows)
    r=7 if fine else 10
    part(k,"stake","plants","K","y",4,[(1140,730,-125,r,r),(1140,1140,-125,r,r)],exp=12)
    blades=(((1645,1030,270),(1590,1010,265),(1575,990,215),(1650,960,195),(1622,1020,285)),((1765,980,80),(1725,975,75),(1715,960,20),(1780,940,20))) if fine else (((1650,1030,270),(1585,1005,250),(1625,975,195)),((1770,980,80),(1720,960,25)))
    for t,(base,tips) in enumerate(zip(((1620,735,240),(1750,735,50)),blades)):
        for i,tip in enumerate(tips):
            mark(k,f"chives-{t+1}-blade-{i}","plants","K",4,base,tip,7 if fine else 11,role="body")
    if fine:
        mass(k,s,"thyme","W",[(1690,775,-255,95,34,80),(1615,770,-200,60,28,58),(1745,770,-300,55,26,45)],star((1700,750,-245),[(1560,738,-250),(1640,738,-345),(1780,738,-350),(1850,738,-230),(1790,738,-135),(1640,738,-130)],16),[(1785,770,-200,60,28,54)])
        part(k,"stump","plants","L","y",4,[(310,730,210,22,22),(310,752,210,18,18)])
    else:
        mass(k,s,"thyme","W",[(1690,775,-255,100,36,85),(1615,770,-195,62,30,60)],star((1700,750,-245),[(1555,738,-255),(1700,738,-352),(1855,738,-215),(1700,738,-120)],22),[(1785,770,-200,62,30,56)])
    r=5 if fine else 10
    mark(k,"vine-1-1","plants","K",4,(1860,735,-30),(1930,792,-120),r,role="body")
    mark(k,"vine-2-1","plants","K",4,(1860,735,-30),(1940,792,60),r,role="body")
    if fine:
        mark(k,"vine-1-2","plants","K",4,(1930,792,-120),(2000,797,-235),r,role="body")
        mark(k,"vine-2-2","plants","K",4,(1940,792,60),(2000,797,175),r,role="body")
        mark(k,"vine-3-1","plants","K",4,(1860,735,-30),(1815,740,-90),r,role="body")
        mass(k,s,"nasturtium","W",[(1930,802,-120,46,14,46),(1978,806,-165,40,13,40),(1972,803,-100,34,12,34),(1945,802,70,44,14,44),(1985,805,112,38,13,38)],shade=[(1978,803,42,32,12,32)])
    else:
        mass(k,s,"nasturtium","W",[(1945,805,-125,55,18,55),(1985,806,-160,45,18,45),(1950,803,85,50,18,50)],shade=[(1985,805,125,42,18,42)])
def plants_coarse(k,s):
    if s=="200":
        mass(k,s,"salad-a","W",[(300,790,-200,100,50,100),(310,788,5,95,48,95),(305,800,-98,80,45,80),(225,778,-110,55,36,55),(390,778,-85,55,36,55)],star((305,758,-95),[(305,740,-335),(180,740,-95),(430,740,-100)],30))
        mass(k,s,"salad-b","W",[(660,790,-210,95,48,95),(650,795,0,105,52,105),(670,785,210,90,45,90),(655,800,-105,80,45,80),(660,800,105,80,45,80),(575,776,-110,50,34,50),(745,776,100,50,34,50)],star((660,758,0),[(520,740,0),(800,740,0),(660,740,335)],30))
        mass(k,s,"kale-1-under","K",[],[((1110,985,-155),(1105,730,-158),25),((1110,960,-155),(960,800,-250),25),((1110,960,-155),(1260,800,-90),25)])
        part(k,"kale-1-blade-along","plants","W","x",4,[(850,1090,-165,15,15),(1110,995,-155,25,75),(1370,1070,-145,15,15)])
        part(k,"kale-1-blade-across","plants","W","z",4,[(1105,1105,-400,15,15),(1110,1005,-155,75,25),(1115,1060,80,15,15)])
        part(k,"kale-1-spike","plants","W","y",4,[(1110,990,-155,45,45),(1112,1135,-152,6,6)])
        mass(k,s,"kale-2-under","K",[],[((1228,900,180),(1238,730,188),22),((1228,880,180),(1090,760,250),22),((1228,880,180),(1370,760,230),22)])
        part(k,"kale-2-blade-along","plants","W","x",4,[(1010,985,195,15,15),(1228,908,180,25,65),(1450,970,165,15,15)])
        part(k,"kale-2-blade-across","plants","W","z",4,[(1235,975,-20,15,15),(1228,916,180,65,25),(1220,990,390,15,15)])
        part(k,"kale-2-spike","plants","W","y",4,[(1228,905,180,40,40),(1225,1035,178,6,6)])
        mark(k,"chives-1","plants","K",4,(1620,735,240),(1625,1020,255),22,role="body")
        mark(k,"chives-2","plants","K",4,(1750,735,50),(1745,975,60),20,role="body")
        mass(k,s,"thyme","W",[(1690,772,-255,100,42,85),(1770,768,-215,62,36,56),(1620,768,-205,62,36,58)],star((1700,752,-245),[(1540,740,-240),(1862,740,-250)],30))
        mass(k,s,"nasturtium","K",[(1945,803,-130,50,15,50),(1985,803,-185,38,15,38),(1975,803,95,42,15,42),(1992,803,140,32,15,32)])
    else:
        mass(k,s,"salad-a","W",[(300,800,-190,120,75,120),(310,800,-5,115,70,115)],star((305,775,-95),[(165,742,-95)],45))
        mass(k,s,"salad-b","W",[(660,805,-185,125,75,125),(650,815,0,125,80,125),(670,800,185,120,72,120)],star((660,775,0),[(815,742,0),(490,742,0)],45))
        mass(k,s,"kale-under","K",[],[((1170,970,10),(1170,735,10),55),((1170,950,10),(1000,790,-150),45),((1170,950,10),(1340,790,170),45)])
        part(k,"kale-blade-along","plants","W","x",4,[(840,1100,10,40,40),(1170,965,10,60,150),(1500,1080,10,40,40)])
        part(k,"kale-blade-across","plants","L","z",4,[(1170,1110,-330,40,40),(1170,985,10,150,60),(1170,1090,350,40,40)])
        part(k,"kale-spike","plants","W","y",4,[(1170,970,10,90,90),(1170,1145,10,10,10)])
        mark(k,"chives","plants","K",4,(1690,735,150),(1690,1010,160),45,role="body")
        mass(k,s,"thyme","W",[(1690,790,-230,120,62,95),(1750,785,-170,80,55,75)])
def figure(k,s):
    if s in ("50","100"):
        box_fine(k,s)
        plants_fine(k,s)
    else:
        box_coarse(k,s)
        plants_coarse(k,s)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)

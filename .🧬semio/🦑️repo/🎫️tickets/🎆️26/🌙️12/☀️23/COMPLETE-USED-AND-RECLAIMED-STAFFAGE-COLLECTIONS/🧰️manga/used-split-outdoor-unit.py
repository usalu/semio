"""❄️ A used split outdoor unit stands on a small pallet: a white casing with one round opening and three white sickle blades behind a black wire guard, a toned fin face with a flattened white patch, and two white wall brackets with black struts standing upside down beside it."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-split-outdoor-unit"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["bleached-paint","galvanised-steel","fins-aluminium","guard-wire","fan-plastic","cover-plastic","brass","compressor-steel","bracket-steel","anchor-steel","spruce-weathered"]
PAINT,ZINC,FINS,WIRE,FAN,COVER,BRASS,DARK,BRACKET,ANCHOR,SPRUCE=range(11)
NOTES=text("A used split outdoor unit stands on a small pallet: white casing, three white sickle blades behind a black wire guard, a toned fin face with a flattened white patch, and two white wall brackets with black struts upside down beside it.","Ein gebrauchtes Split-Außengerät steht auf einer kleinen Palette: weißes Gehäuse, drei weiße Sichelflügel hinter schwarzem Drahtgitter, eine getönte Lamellenfläche mit platt gedrückter weißer Stelle und daneben zwei weiße Wandkonsolen mit schwarzen Streben auf dem Kopf.")
DECISIONS=bilingual_decisions([
["Hollow casing with a real round opening: toned coil inside, a black crescent of cast shadow, three white blades with a black trailing edge, guard of rim, two rings, eight spokes and cap; fin lines with two flattened white patches, label ghost, rust runs, capped valves, white brackets with a black strut and black channel groove, cut white anchors in black plates on the legs, split bearer.","Hohles Gehäuse mit echter runder Öffnung: innen das getönte Register, eine schwarze Schattensichel, drei weiße Flügel mit schwarzer Hinterkante, Gitter aus Rand, zwei Ringen, acht Speichen und Kappe; Lamellenstriche mit zwei platt gedrückten weißen Stellen, Schatten des Aufklebers, Rostläufer, verschlossene Ventile, weiße Konsolen mit schwarzer Strebe und schwarzer Profilnut, abgeschnittene weiße Anker in schwarzen Platten an den Schenkeln, gerissenes Lagerholz."],
["The same hollow casing and three blades; guard of rim, one ring, four spokes and cap; four fin lines, both white patches, label ghost, one rust run, valves as black stubs, white brackets with a black strut, three deck boards.","Dasselbe hohle Gehäuse und drei Flügel; Gitter aus Rand, einem Ring, vier Speichen und Kappe; vier Lamellenstriche, beide weiße Stellen, Aufkleberschatten, ein Rostläufer, Ventile als schwarze Stummel, weiße Konsolen mit schwarzer Strebe, drei Deckbretter."],
["Hollow white casing on a black plinth, round opening with black rim and cap, three white blades on the toned coil, black shadow edge at the valve end, two black bracket angles, white deck and bearers.","Hohles weißes Gehäuse auf schwarzem Sockel, runde Öffnung mit schwarzem Rand und Kappe, drei weiße Flügel vor dem getönten Register, schwarze Schattenkante am Ventilende, zwei schwarze Konsolwinkel, weißes Deck auf weißen Lagern."],
["A white box with one black disc and a white propeller, a black coil end, one black angle beside it, a white pallet slab.","Ein weißer Kasten mit einer schwarzen Scheibe und weißem Propeller, ein schwarzes Registerende, daneben ein schwarzer Winkel, eine weiße Palettenplatte."]],
["Outside dimensions, fan position off centre, bracket sections and pallet are true; sheets are thickened to 8, 15 and 30 mm and guard wires to 6 to 8, 10 to 12 and 22 mm.","Außenmaße, außermittige Lage des Ventilators, Konsolquerschnitte und Palette sind wahr; Bleche sind auf 8, 15 und 30 mm verstärkt, Gitterdrähte auf 6 bis 8, 10 bis 12 und 22 mm."],
["Compressor, accumulator, control box and pipework behind the closed service panel.","Verdichter, Abscheider, Schaltkasten und Rohrleitungen hinter dem geschlossenen Servicefeld."])
VOLUME_DECISIONS=DECISIONS
FY,FZ=400,-30
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body"):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right: the smallest z lies on top."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1),reach(0,1),reach(1,1)),material=material,role=role)
def stroke(k,id,bone,ink,material,ends,side=1,role="texture",views="efp"):
    """🖌️ As the library stroke, with the true depth for the side elevation and a choice of views."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    depth=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t))
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=tuple(d if v in views else None for v,d in zip("efp",depth)),material=material,role=role)
def slab(k,id,bone,ink,slot,x,y,z,role="body"):
    """🧱️ One sharp box from its three spans in millimetres, with its rectangle in every view."""
    (x0,x1),(y0,y1),(z0,z1)=[(v[0]/1000,v[1]/1000) for v in (x,y,z)]
    y0,y1=y0+k.lift[1],y1+k.lift[1]
    k.box(id,bone,SWATCH[ink],((x0+x1)/2,(y0+y1)/2,(z0+z1)/2),(x1-x0,y1-y0,z1-z0),material=M[slot],role=role)
    k.el(id,bone,P([(x0,y0),(x1,y0),(x1,y1),(x0,y1)]),SWATCH[ink],role=role,z=-z0)
    k.fr(id,bone,P([(z0,y0),(z1,y0),(z1,y1),(z0,y1)]),SWATCH[ink],role=role,z=x1)
    k.pl(id,bone,P([(x0,z0),(x1,z0),(x1,z1),(x0,z1)]),SWATCH[ink],role=role,z=y1)
def clockwise(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def metres(points):
    return [(a/1000,b/1000) for a,b in points]
def polar(rows,turn=0):
    """🧭️ Points `(radius, degrees from the top towards the valve end)` about the shaft as `(y, z)`."""
    return [(FY+r*math.cos(math.radians(turn+a)),FZ+r*math.sin(math.radians(turn+a))) for r,a in rows]
def disc(radius,count=32):
    return polar([(radius,360*i/count) for i in range(count)])
def across(k,id,bone,ink,slot,outline,x,hole=None,role="body",front=None,edges=True,solid=None):
    """🪟️ A sheet across the air stream: outline `(y, z)` between two x; `front` is its paint order there when it stands behind the opening."""
    pts=metres(outline)
    x0,x1=x[0]/1000,x[1]/1000
    ys,zs=[p[0] for p in pts],[p[1] for p in pts]
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],"front",clockwise(pts),x0,x1,material=M[slot],role=solid or role,**({"holes":[clockwise(metres(hole))]} if hole else {}))
    k.fr(id,bone,P([(z,y) for y,z in pts]),SWATCH[ink],role=role,z=x1 if front is None else front)
    if edges:
        k.el(id,bone,P([(x0,min(ys)),(x1,min(ys)),(x1,max(ys)),(x0,max(ys))]),SWATCH[ink],role=role,z=-min(zs))
        k.pl(id,bone,P([(x0,min(zs)),(x1,min(zs)),(x1,max(zs)),(x0,max(zs))]),SWATCH[ink],role=role,z=max(ys))
def along(k,id,bone,ink,slot,outline,z,role="texture"):
    """🩹️ A flat mark on the coil end: outline `(x, y)` between two z, seen in the side elevation."""
    pts=metres(outline)
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],"side",clockwise(pts),z[0]/1000,z[1]/1000,material=M[slot],role=role)
    k.el(id,bone,P(pts),SWATCH[ink],role=role,z=-z[0]/1000)
def hoop(k,id,x,radius,wire,edges=False):
    """➰️ One guard ring as a turned wire; in the front view one ring figure cut open at its foot."""
    if k.m:
        k.m.rev(id,"unit","black",(0,FY/1000,FZ/1000),(1,0,0),[(a/1000,b/1000) for a,b in ((x-wire,radius-wire),(x-wire,radius+wire),(x+wire,radius+wire),(x+wire,radius-wire),(x-wire,radius-wire))],material=M[WIRE],role="texture")
    turn=[180+360*i/40 for i in range(41)]
    ring=polar([(radius+wire,a) for a in turn]+[(radius-wire,a) for a in turn[::-1]])
    k.fr(id,"unit",P([(z/1000,y/1000) for y,z in ring]),"black",role="texture",z=(x+wire)/1000)
    if edges:
        a,b=(x-wire)/1000,(x+wire)/1000
        lo,hi=(FY-radius-wire)/1000,(FY+radius+wire)/1000
        near,far=(FZ-radius-wire)/1000,(FZ+radius+wire)/1000
        k.el(id,"unit",P([(a,lo),(b,lo),(b,hi),(a,hi)]),"black",role="texture",z=-near)
        k.pl(id,"unit",P([(a,near),(b,near),(b,far),(a,far)]),"black",role="texture",z=hi)
def bulge(k,pen):
    """🕸️ The guard seen edge-on: the rim as one stroke along the casing and the four outer wires which run up to the cap."""
    r=pen/1000
    k.el("guard-bulge-rim","unit",P(metres([(295,170),(303,170),(303,630),(295,630)])),"black",role="texture",z=.262)
    k.pl("guard-bulge-rim","unit",P(metres([(295,-260),(303,-260),(303,200),(295,200)])),"black",role="texture",z=.631)
    for name,rim,cap in (("low",172,368),("high",628,432)):
        k.el(f"guard-bulge-{name}","unit",P([(.303,rim/1000),(.303,rim/1000+(r if rim<400 else -r)*3),(.318-r,cap/1000),(.318,cap/1000)]),"black",role="texture",z=.263)
        k.pl(f"guard-bulge-{name}","unit",P([(.303,rim/1000-.43),(.303,rim/1000-.43+(r if rim<400 else -r)*3),(.318-r,cap/1000-.43),(.318,cap/1000-.43)]),"black",role="texture",z=.632)
def opening(k,radius):
    """🕳️ The front view of the hole in the front panel: the toned coil at the back of the casing."""
    k.fr("fan-opening","unit",P([(z/1000,y/1000) for y,z in disc(radius)]),"tone-dark",z=.2951)
def crescent(k,radius,x,shift):
    """🌙️ The shadow which the upper left edge of the opening throws into the hole."""
    outer=polar([(radius,a) for a in range(-125,36,10)])
    inner=[(y-shift,z+shift) for y,z in polar([(radius-6,a) for a in range(25,-116,-10)])]
    across(k,"opening-shadow","unit","K",PAINT,outer+inner,x,role="texture",front=.2958,edges=False)
def blades(k,outline,x,shade=None):
    for n,turn in enumerate((0,120,240)):
        across(k,f"fan-blade-{n+1}","fan","W",FAN,polar(outline,turn),x,front=.2953,edges=False,solid="texture")
        if shade:
            across(k,f"fan-blade-shade-{n+1}","fan","K",FAN,polar(shade,turn),(x[1],x[1]+2),role="texture",front=.2954,edges=False)
def hub(k,ink,radius,x):
    """🔘️ The hub turns on the shaft behind the guard cap."""
    if k.m:
        k.m.rev("fan-hub","fan",SWATCH[ink],(0,FY/1000,FZ/1000),(1,0,0),[(x[0]/1000,0),(x[0]/1000,radius/1000),(x[1]/1000,radius/1000),(x[1]/1000,0)],material=M[FAN])
    k.fr("fan-hub","fan",P([(z/1000,y/1000) for y,z in disc(radius,24)]),SWATCH[ink],z=.2956)
def strut(k,name,bone,z,half):
    """📐️ The diagonal flat bar, typed in the frame of the bracket: along the arm, down the wall leg."""
    k.limb(f"strut-{name}",bone,"black",[(.02,-.27,0,.0195,half/1000),(.33,-.02,0,.0195,half/1000)],e=40,z=((half-z)/1000,.53,.37),material=M[BRACKET])
def shell(k,wall,front,top,pan):
    """📦️ The hollow casing: every wall its own plate."""
    lid=650-top
    slab(k,"base-pan","unit",pan,ZINC,(30,295),(120,150),(-300,460))
    slab(k,"coil-back","unit","D",FINS,(30,55),(150,lid),(-300,220))
    slab(k,"coil-side","unit","D",FINS,(55,235),(150,lid),(-300,-275))
    slab(k,"back-panel","unit","W",PAINT,(30,30+wall),(150,lid),(220,460))
    slab(k,"partition","unit","K",ZINC,(30+wall,front),(150,lid),(220,220+wall))
    slab(k,"side-panel","unit","L",PAINT,(30+wall,front),(150,lid),(460-wall,460))
    slab(k,"side-strip","unit","W",PAINT,(235,front),(150,lid),(-300,-300+wall))
    slab(k,"top-panel","unit","W",PAINT,(30,295),(lid,650),(-300,460))
    across(k,"front-panel","unit","W",PAINT,[(150,-300),(150,460),(lid,460),(lid,-300)],(front,295),hole=disc(215))
def feet(k):
    slab(k,"foot-near","unit","K",ZINC,(30,310),(100,120),(-215,-165))
    slab(k,"foot-far","unit","K",ZINC,(30,310),(100,120),(325,375))
def bearers(k,ink,top):
    for name,z0 in (("near",-500),("mid",-40),("far",420)):
        slab(k,f"bearer-{name}","pallet",ink,SPRUCE,(0,600),(0,top),(z0,z0+80))
def detailed(k):
    bearers(k,"L",80)
    for n,x in enumerate((0,125,250,375,500)):
        slab(k,f"deck-board-{n+1}","pallet","WWWLW"[n],SPRUCE,(x,x+100),(80,100),(-500,500))
    stroke(k,"bearer-split","pallet","K",M[SPRUCE],"595,78,14,6 600,8,-16,0",views="f")
    stroke(k,"bearer-split-fork","pallet","K",M[SPRUCE],"597,46,2,4 600,12,22,0",views="f")
    feet(k)
    shell(k,8,287,8,"D")
    for n,x in enumerate((58,86,114,142,170,198,222)):
        slab(k,f"fin-side-{n+1}","unit","K",FINS,(x-4,x+4),(156,636),(-302,-300),role="texture")
    for n,z in enumerate((-272,-232,-192,-152,-112,-72,-32,8,48,88,128,168,204)):
        slab(k,f"fin-back-{n+1}","unit","K",FINS,(28,30),(156,636),(z-4,z+4),role="texture")
    along(k,"fin-dent-side","unit","W",FINS,[(76,412),(98,384),(146,394),(168,440),(158,502),(116,528),(80,498)],(-304,-302),role="body")
    for n,ends in enumerate(("92,488,-305,4 122,412,-305,0","116,506,-305,5 148,424,-305,0")):
        stroke(k,f"fin-crease-side-{n+1}","unit","K",M[FINS],ends,views="e")
    across(k,"fin-dent-back","unit","W",FINS,[(272,-208),(302,-240),(372,-234),(412,-188),(402,-90),(352,-42),(292,-70),(262,-140)],(26,28),front=.028,edges=False)
    for n,ends in enumerate(("25,384,-206,5 25,290,-176,0","25,396,-156,6 25,284,-124,0","25,374,-100,5 25,306,-78,0")):
        stroke(k,f"fin-crease-back-{n+1}","unit","K",M[FINS],ends,views="")
    slab(k,"motor-rail-near","unit","K",ZINC,(130,145),(150,642),(-85,-65))
    slab(k,"motor-rail-far","unit","K",ZINC,(130,145),(150,642),(5,25))
    opening(k,215)
    for name,z0,lo,hi in (("near",-85,194,606),("far",5,192,608)):
        k.fr(f"motor-rail-seen-{name}","unit",P(metres([(z0,lo),(z0+20,lo),(z0+20,hi),(z0,hi)])),"black",role="texture",z=.2952)
    profile(k,"fan-motor","unit","K","x",M[ZINC],"115,400,-30,45,45 200,400,-30,45,45",exp=2)
    blades(k,[(46,-36),(110,-42),(178,-34),(204,-20),(206,6),(198,24),(140,24),(90,30),(46,36)],(248,253),[(60,34),(90,29),(140,23),(198,23),(202,14),(140,14),(90,18)])
    hub(k,"W",50,(200,255))
    crescent(k,214,(280,285),24)
    hoop(k,"guard-rim",300,226,4)
    hoop(k,"guard-ring-1",304,164,3)
    hoop(k,"guard-ring-2",309,100,3)
    for n in range(8):
        (y0,z0),(y1,z1)=polar([(30,22.5+45*n),(226,22.5+45*n)])
        stroke(k,f"guard-spoke-{n+1}","unit","K",M[WIRE],f"314,{y0:.1f},{z0:.1f},3 300,{y1:.1f},{z1:.1f},3",views="f")
    bulge(k,6)
    profile(k,"guard-cap","unit","K","x",M[WIRE],"306,400,-30,32,32 318,400,-30,30,30",exp=2)
    for n,z in enumerate((-190,-30,130,340)):
        slab(k,f"lid-rib-{n+1}","unit","W",PAINT,(78,248),(650,653),(z-24,z+24))
        slab(k,f"lid-rib-shade-{n+1}","unit","K",PAINT,(236,248),(653,654),(z-24,z+24),role="texture")
    slab(k,"lid-seam","unit","K",PAINT,(30,295),(650,651),(231,239),role="texture")
    slab(k,"front-seam","unit","K",PAINT,(295,296),(156,642),(231,239),role="texture")
    slab(k,"front-shade","unit","D",PAINT,(295,297),(150,642),(422,460),role="texture")
    slab(k,"label-ghost","unit","L",PAINT,(295,297),(486,566),(274,394),role="texture")
    stroke(k,"bleach-line","unit","K",M[PAINT],"296,600,262,5 296,592,408,0",views="f")
    for n,ends in enumerate(("296,236,138,7 296,162,136,0","296,226,154,5 296,186,153,0","296,234,-202,6 296,176,-204,0","296,262,-284,7 296,154,-288,3")):
        stroke(k,f"rust-run-{n+1}","unit","K",M[PAINT],ends,views="f")
    slab(k,"rust-corner","unit","L",PAINT,(295,297),(150,196),(-300,-248),role="texture")
    slab(k,"side-cover","unit","W",COVER,(90,240),(310,550),(460,480))
    slab(k,"side-cover-grip","unit","K",COVER,(135,195),(330,350),(480,482),role="texture")
    for name,y,body,nut in (("liquid",200,11,16),("gas",256,13,19)):
        profile(k,f"{name}-valve","unit","K","z",M[BRASS],f"190,{y},460,{body},{body} 190,{y},486,{body},{body}",exp=2)
        profile(k,f"{name}-flare-cap","unit","K","z",M[BRASS],f"190,{y},486,{nut},{nut} 190,{y},500,{nut},{nut}",exp=2)
        profile(k,f"{name}-stem-cap","unit","K","x",M[BRASS],f"196,{y},474,9,9 222,{y},474,9,9",exp=2)
    for name,z in (("near",-450),("far",-380)):
        bone=f"bracket-{name}"
        profile(k,f"arm-{name}",bone,"W","x",M[BRACKET],f"130,115,{z},15,20 550,115,{z},15,20",exp=40)
        profile(k,f"arm-groove-{name}",bone,"K","x",M[BRACKET],f"150,130.5,{z},1,6 500,130.5,{z},1,6",exp=40,role="texture")
        profile(k,f"leg-{name}",bone,"W","y",M[BRACKET],f"534,130,{z},12,20 534,400,{z},12,20",exp=40)
        profile(k,f"leg-groove-{name}",bone,"K","y",M[BRACKET],f"521.5,150,{z},1,6 521.5,380,{z},1,6",exp=40,role="texture")
        strut(k,name,bone,z,5)
        for part,y in (("upper",160),("lower",300)):
            profile(k,f"anchor-plate-{name}-{part}",bone,"K","x",M[ANCHOR],f"546,{y},{z},14,14 548,{y},{z},14,14",exp=2,role="texture")
            profile(k,f"anchor-{name}-{part}",bone,"W","x",M[ANCHOR],f"544,{y},{z},7,7 550,{y},{z},7,7",exp=2,role="texture")
            profile(k,f"anchor-nut-{name}-{part}",bone,"K","x",M[ANCHOR],f"512,{y},{z},9,9 522,{y},{z},9,9",exp=2,role="texture")
def reduced(k):
    bearers(k,"L",80)
    for n,x in enumerate((0,220,440)):
        slab(k,f"deck-board-{n+1}","pallet","W",SPRUCE,(x,x+160),(80,100),(-500,500))
    feet(k)
    shell(k,15,280,15,"K")
    for n,x in enumerate((80,132,184)):
        slab(k,f"fin-side-{n+1}","unit","K",FINS,(x-9,x+9),(162,628),(-304,-300),role="texture")
    for n,z in enumerate((-240,-170,-100,-30,40,110,180)):
        slab(k,f"fin-back-{n+1}","unit","K",FINS,(26,30),(162,628),(z-9,z+9),role="texture")
    along(k,"fin-dent-side","unit","W",FINS,[(66,404),(100,370),(164,384),(186,444),(170,512),(112,540),(70,500)],(-308,-304),role="body")
    across(k,"fin-dent-back","unit","W",FINS,[(264,-212),(300,-248),(378,-240),(420,-186),(404,-82),(350,-34),(284,-66),(256,-140)],(22,26),front=.026,edges=False)
    slab(k,"motor-post","unit","K",ZINC,(130,145),(150,635),(-45,-15))
    opening(k,215)
    k.fr("motor-post-seen","unit",P(metres([(-45,188),(-15,188),(-15,612),(-45,612)])),"black",role="texture",z=.2952)
    blades(k,[(46,-40),(120,-44),(190,-30),(206,-6),(200,24),(130,28),(46,40)],(242,252),[(66,36),(130,26),(200,22),(204,11),(130,13)])
    hub(k,"W",54,(200,250))
    crescent(k,214,(270,278),26)
    hoop(k,"guard-rim",303,226,6)
    hoop(k,"guard-ring",308,130,5)
    for n in range(4):
        (y0,z0),(y1,z1)=polar([(36,45+90*n),(226,45+90*n)])
        stroke(k,f"guard-spoke-{n+1}","unit","K",M[WIRE],f"311,{y0:.1f},{z0:.1f},5 303,{y1:.1f},{z1:.1f},5",views="f")
    bulge(k,9)
    profile(k,"guard-cap","unit","K","x",M[WIRE],"300,400,-30,40,40 318,400,-30,36,36",exp=2)
    slab(k,"lid-seam","unit","K",PAINT,(30,295),(650,653),(225,243),role="texture")
    slab(k,"front-shade","unit","D",PAINT,(295,299),(150,635),(388,460),role="texture")
    slab(k,"label-ghost","unit","L",PAINT,(295,299),(480,560),(250,350),role="texture")
    stroke(k,"rust-run","unit","K",M[PAINT],"298,240,152,11 298,160,150,0",views="f")
    slab(k,"side-cover","unit","W",COVER,(90,240),(310,550),(460,480))
    for name,y,r in (("liquid",196,14),("gas",256,18)):
        profile(k,f"{name}-valve","unit","K","z",M[BRASS],f"190,{y},460,{r},{r} 190,{y},500,{r},{r}",exp=2)
    for name,z in (("near",-450),("far",-380)):
        bone=f"bracket-{name}"
        profile(k,f"arm-{name}",bone,"W","x",M[BRACKET],f"130,115,{z},15,20 550,115,{z},15,20",exp=40)
        profile(k,f"leg-{name}",bone,"W","y",M[BRACKET],f"535,130,{z},15,20 535,400,{z},15,20",exp=40)
        strut(k,name,bone,z,7.5)
def coarse(k):
    bearers(k,"W",70)
    slab(k,"deck","pallet","W",SPRUCE,(0,600),(70,100),(-500,500))
    slab(k,"plinth","unit","K",ZINC,(30,295),(100,150),(-300,460))
    slab(k,"coil-back","unit","D",FINS,(30,60),(150,620),(-300,220))
    slab(k,"coil-side","unit","D",FINS,(60,235),(150,620),(-300,-270))
    slab(k,"back-panel","unit","W",PAINT,(30,60),(150,620),(220,460))
    slab(k,"partition","unit","K",ZINC,(60,265),(150,620),(220,250))
    slab(k,"side-panel","unit","W",PAINT,(60,265),(150,620),(430,460))
    slab(k,"side-strip","unit","W",PAINT,(235,265),(150,620),(-300,-270))
    slab(k,"top-panel","unit","W",PAINT,(30,295),(620,650),(-300,460))
    across(k,"front-panel","unit","W",PAINT,[(150,-300),(150,460),(620,460),(620,-300)],(265,295),hole=disc(210))
    opening(k,210)
    blades(k,[(40,-46),(120,-46),(196,-28),(204,0),(196,26),(120,30),(40,46)],(232,262))
    hoop(k,"guard-rim",302,212,11,edges=True)
    profile(k,"guard-cap","unit","K","x",M[WIRE],"262,400,-30,48,48 318,400,-30,46,46",exp=2)
    slab(k,"front-shade","unit","K",PAINT,(295,303),(150,620),(410,460),role="texture")
    slab(k,"valve-block","unit","K",BRASS,(165,215),(185,275),(460,500))
    for name,z in (("near",-450),("far",-380)):
        bone=f"bracket-{name}"
        profile(k,f"arm-{name}",bone,"K","x",M[BRACKET],f"130,115,{z},15,20 550,115,{z},15,20",exp=40)
        profile(k,f"leg-{name}",bone,"K","y",M[BRACKET],f"535,130,{z},15,20 535,400,{z},15,20",exp=40)
def sign(k):
    slab(k,"pallet","pallet","W",SPRUCE,(0,600),(0,100),(-500,500))
    slab(k,"casing","unit","W",PAINT,(30,295),(100,650),(-300,460))
    slab(k,"coil-end","unit","K",FINS,(30,190),(215,585),(-308,-300),role="texture")
    slab(k,"coil-back","unit","K",FINS,(22,30),(215,585),(-300,160),role="texture")
    profile(k,"guard-disc","unit","K","x",M[WIRE],"295,400,-30,205,205 312,400,-30,205,205",exp=2)
    propeller=[(34,-90),(172,-34),(180,-17),(182,0),(180,17),(172,34),(34,90),(172,146),(180,163),(182,180),(180,197),(172,214)]
    across(k,"fan-propeller","fan","W",FAN,polar(propeller,45),(312,318),role="texture",edges=False)
    slab(k,"valve-block","unit","K",BRASS,(110,210),(170,270),(460,500))
    profile(k,"bracket-arm","bracket-near","K","x",M[BRACKET],"130,137,-430,37,45 550,137,-430,37,45",exp=40)
    profile(k,"bracket-leg","bracket-near","K","y",M[BRACKET],"513,174,-430,37,45 513,400,-430,37,45",exp=40)
def figure(k,s):
    {"50":detailed,"100":reduced,"200":coarse,"500":sign}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)

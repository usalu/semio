"""🗼️ A used cooling tower stands on two bearers: a white upright box on a black skid frame, a black louvre band with white crusted slats between white posts, a round black well in the deck, one black shadow face, and the flared white fan ring with its black wire guard lying open on the ground beside it."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-cooling-tower"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["grp-weathered","pvc-fill-scaled","pvc-grey","galvanised-steel","painted-steel","aluminium","spruce-weathered"]
GRP,FILL,PVC,GALV,PAINT,ALU,WOOD=range(7)
NOTES=text("A used cooling tower stands on two bearers: a white upright box on a black skid frame, a black louvre band with white crusted slats between white posts, a round black well in the deck, one black shadow face, and the flared white fan ring with its black wire guard lying open on the ground beside it.","Ein gebrauchter Kühlturm steht auf zwei Kanthölzern: ein weißer aufrechter Kasten auf schwarzem Kufenrahmen, ein schwarzes Lamellenband mit weißen verkrusteten Lamellen zwischen weißen Pfosten, ein runder schwarzer Schacht im Deck, eine schwarze Schattenfläche und daneben der ausgestellte weiße Ventilatorring mit schwarzem Drahtschutzgitter offen am Boden.")
DECISIONS=bilingual_decisions([
["White casing with a black left face and a toned connection face; toned hatch with a black edge and two latches; four white slats per face with a toned lime crust and runs before a black core; toned lime line with runs on the basin; black chalk strokes under the deck edge; black well with a toned eliminator, five black blades, a white lime patch and eight empty black studs; dark moss on one corner; white capped stubs and a black blank; open ring with a toned inside, a black foot, black dirt strokes, four toned blades, a white bridge, a dark motor and a black guard of rim, one hoop and two rods.","Weißes Gehäuse mit schwarzer linker Seite und getönter Anschlussseite; getönte Luke mit schwarzer Kante und zwei Riegeln; vier weiße Lamellen je Seite mit getönter Kalkkruste und Läufen vor schwarzem Kern; getönte Kalklinie mit Läufen am Becken; schwarze Kreidestriche unter der Deckkante; schwarzer Schacht mit getöntem Abscheider, fünf schwarzen Lamellen, weißem Kalkfleck und acht leeren schwarzen Stehbolzen; dunkles Moos an einer Ecke; weiße verschlossene Stutzen und ein schwarzer Blinddeckel; offener Ring mit getönter Innenseite, schwarzem Fuß, schwarzen Schmutzstrichen, vier getönten Schaufeln, weißer Brücke, dunklem Motor und schwarzem Schutzgitter aus Rand, einem Reifen und zwei Stäben."],
["White casing with a black left face and a toned connection face; toned hatch with a black edge; three slats per face with a toned lime crust; one lime line with two runs; two chalk strokes; black well with a toned floor and three blades; moss corner; outlet with a black blank and a black spray stub; ring with a toned inside, a black foot, two dirt strokes, four toned blades, one white bridge and a guard of rim, one hoop and one rod.","Weißes Gehäuse mit schwarzer linker Seite und getönter Anschlussseite; getönte Luke mit schwarzer Kante; drei Lamellen je Seite mit getönter Kalkkruste; eine Kalklinie mit zwei Läufen; zwei Kreidestriche; schwarzer Schacht mit getöntem Boden und drei Lamellen; Moosecke; Ablauf mit schwarzem Blinddeckel und schwarzer Sprühstutzen; Ring mit getönter Innenseite, schwarzem Fuß, zwei Schmutzstrichen, vier getönten Schaufeln, einer weißen Brücke und einem Schutzgitter aus Rand, einem Reifen und einem Stab."],
["White box on a black frame, two white slats per face in the black band, black well, black left face, one toned connection face, black outlet; white ring with a black foot and rim, four white blades under one white bridge.","Weißer Kasten auf schwarzem Rahmen, zwei weiße Lamellen je Seite im schwarzen Band, schwarzer Schacht, schwarze linke Seite, eine getönte Anschlussseite, schwarzer Ablauf; weißer Ring mit schwarzem Fuß und Rand, vier weiße Schaufeln unter einer weißen Brücke."],
["A sign: white box with a black band low down, a black round well and one black face on black bearers, beside a white ring with a black rim and one black bar.","Ein Zeichen: weißer Kasten mit schwarzem Band unten, schwarzem rundem Schacht und einer schwarzen Seite auf schwarzen Kanthölzern, daneben ein weißer Ring mit schwarzem Rand und einem schwarzen Steg."]],
["True box, band, well, collar, ring and bearers; slats as upright strips 70, 90 and 110 mm high instead of boards sloping at 45°; guard wire 10 mm at 1:50 and 20 mm at 1:100 instead of 8 mm; shadow and tone faces stand 4 to 25 mm proud.","Kasten, Band, Schacht, Kragen, Ring und Kanthölzer in wahrer Größe; Lamellen als stehende Streifen von 70, 90 und 110 mm Höhe statt unter 45° geneigter Bretter; Schutzgitterdraht 10 mm bei 1:50 und 20 mm bei 1:100 statt 8 mm; Schatten- und Tonflächen stehen 4 bis 25 mm vor."],
["Fill, spray header and laterals, supports, panel joints and ring ribs; studs, latches, overflow, make-up stub, terminal box and lime patch from 1:100; hatch, lugs, motor, hoops, lime and chalk from 1:200; posts, slats, stubs and fan at 1:500.","Füllkörper, Sprührohr und Verteiler, Auflager, Plattenfugen und Ringrippen; Stehbolzen, Riegel, Überlauf, Nachspeisestutzen, Klemmkasten und Kalkfleck ab 1:100; Luke, Ösen, Motor, Reifen, Kalk und Kreide ab 1:200; Pfosten, Lamellen, Stutzen und Ventilator bei 1:500."])
VOLUME_DECISIONS=DECISIONS
TX,RX=650,2100
def clockwise(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def metres(points):
    return [(a/1000,b/1000) for a,b in points]
def circle(cx,r,n=40):
    return [(r*math.sin(math.tau*i/n)/1000,(cx+r*math.cos(math.tau*i/n))/1000) for i in range(n)]
def band(cx,r1,r0,n=40):
    """⭕️ A flat annulus in the plan as one outline with a slit."""
    outer=[((cx+r1*math.cos(math.tau*i/n))/1000,r1*math.sin(math.tau*i/n)/1000) for i in range(n+1)]
    inner=[((cx+r0*math.cos(math.tau*i/n))/1000,r0*math.sin(math.tau*i/n)/1000) for i in range(n,-1,-1)]
    return outer+inner
def slab(k,id,bone,ink,slot,x,y,z,role="body",views="efp",plan=None):
    """🧱️ One sharp box from its three spans in millimetres, with its rectangle in every view it is seen in."""
    (x0,x1),(y0,y1),(z0,z1)=[(v[0]/1000,v[1]/1000) for v in (x,y,z)]
    k.box(id,bone,SWATCH[ink],((x0+x1)/2,(y0+y1)/2,(z0+z1)/2),(x1-x0,y1-y0,z1-z0),material=M[slot],role=role)
    if "e" in views:
        k.el(id,bone,P([(x0,y0),(x1,y0),(x1,y1),(x0,y1)]),SWATCH[ink],role=role,z=-z0)
    if "f" in views:
        k.fr(id,bone,P([(z0,y0),(z1,y0),(z1,y1),(z0,y1)]),SWATCH[ink],role=role,z=x1)
    if "p" in views:
        k.pl(id,bone,P([(x0,z0),(x1,z0),(x1,z1),(x0,z1)]),SWATCH[ink],role=role,z=y1 if plan is None else plan)
def mark(k,id,bone,ink,slot,face,outline,at,proud,plan=None,role="texture"):
    """🔖️ A flat patch `proud` millimetres on a face: `right` with an outline (x, y), `left` likewise on the far side, `ahead` with (z, y), `behind` likewise on the far side, `top` with (x, z)."""
    pts,a,b=metres(outline),at/1000,(at+(-proud if face in ("right","behind") else proud))/1000
    plane,profile={"right":("side",pts),"left":("side",pts),"ahead":("front",[(y,z) for z,y in pts]),"behind":("front",[(y,z) for z,y in pts]),"top":("top",[(z,x) for x,z in pts])}[face]
    k.ext(id,bone,SWATCH[ink],plane,clockwise(profile),min(a,b),max(a,b),material=M[slot],role=role)
    if face in ("right","ahead","top"):
        {"right":k.el,"ahead":k.fr,"top":k.pl}[face](id,bone,P(pts),SWATCH[ink],role=role,z=-b if face=="right" else b if plan is None else plan)
def pen(k,id,bone,ink,slot,ends,role="texture",views="efp",over=None):
    """🖌️ One round stroke `x,y,z,r x,y,z,r` in millimetres; `over` gives the paint depth in metres per view for a stroke on a flared shell, whose own depth is that of its widest rim."""
    (a,r),(b,t)=[(tuple(float(v)/1000 for v in sample.split(",")[:3]),float(sample.split(",")[3])/1000) for sample in ends.split()]
    depth=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t))
    depth=tuple((over or {}).get(v,d) for d,v in zip(depth,"efp"))
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=tuple(o if v in views else None for o,v in zip(depth,"efp")),material=M[slot],role=role)
def stub(k,id,bone,ink,slot,ends):
    """🥫️ One flat-ended round stub lying ahead, `x,y,z,r x,y,z,r` in millimetres with one radius."""
    (x0,y,z,r),(x1,_,_,_)=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    k.ext(id,bone,SWATCH[ink],"front",clockwise([(y+r*math.cos(math.tau*i/24),z+r*math.sin(math.tau*i/24)) for i in range(24)]),x0,x1,material=M[slot])
    k.el(id,bone,P([(x0,y-r),(x1,y-r),(x1,y+r),(x0,y+r)]),SWATCH[ink],z=r-z)
    k.fr(id,bone,E(z,y,r,r),SWATCH[ink],z=x1)
    k.pl(id,bone,P([(x0,z-r),(x1,z-r),(x1,z+r),(x0,z+r)]),SWATCH[ink],z=y+r)
def ring(k,id,bone,ink,slot,cx,r1,r0,y0,y1,role="body",views="efp",plan=None,disc=False):
    """⭕️ One upright round ring or disc about a vertical axis at `cx` between two heights; in the plan an annulus, or a full disc when asked."""
    a,b,r=y0/1000,y1/1000,r1/1000
    if k.m:
        if r0:
            k.m.ext(id,bone,SWATCH[ink],"top",clockwise(circle(cx,r1)),a,b,holes=[clockwise(circle(cx,r0))],material=M[slot],role=role)
        else:
            k.m.rev(id,bone,SWATCH[ink],(cx/1000,0,0),(0,1,0),[(a,0),(a,r),(b,r),(b,0)],material=M[slot],role=role)
    if "e" in views:
        k.el(id,bone,P([(cx/1000-r,a),(cx/1000+r,a),(cx/1000+r,b),(cx/1000-r,b)]),SWATCH[ink],role=role,z=r+.002)
    if "f" in views:
        k.fr(id,bone,P([(-r,a),(r,a),(r,b),(-r,b)]),SWATCH[ink],role=role,z=cx/1000+r+.002)
    if "p" in views:
        k.pl(id,bone,E(cx/1000,0,r,r) if disc or not r0 else P(band(cx,r1,r0)),SWATCH[ink],role=role if disc or not r0 else "texture",z=b if plan is None else plan)
def cone(k,id,bone,ink,slot,cx,loop,role="body",views="ef",over=0):
    """🏺️ A turned hollow shell from its closed wall section `(height, radius)` in millimetres, a trapezoid in both elevations; `over` lifts the paint depth of a band lying on a wider shell by that many metres."""
    if k.m:
        k.m.rev(id,bone,SWATCH[ink],(cx/1000,0,0),(0,1,0),[(h/1000,r/1000) for h,r in loop+loop[:1]],material=M[slot],role=role)
    low,high=min(loop),max(loop)
    r0=max(r for h,r in loop if h==low[0])/1000
    r1=max(r for h,r in loop if h==high[0])/1000
    a,b,c=low[0]/1000,high[0]/1000,cx/1000
    if "e" in views:
        k.el(id,bone,P([(c-r0,a),(c+r0,a),(c+r1,b),(c-r1,b)]),SWATCH[ink],role=role,z=max(r0,r1)+over)
    if "f" in views:
        k.fr(id,bone,P([(-r0,a),(r0,a),(r1,b),(-r1,b)]),SWATCH[ink],role=role,z=c+max(r0,r1)+over)
def well(k,id,ink,r,y0,y1,views="efp"):
    """🕳️ The square casing as one piece with the round well open from the deck down."""
    a,b=y0/1000,y1/1000
    k.ext(id,"tower",SWATCH[ink],"top",clockwise([(-.65,0),(.65,0),(.65,1.3),(-.65,1.3)]),a,b,holes=[clockwise(circle(TX,r))],material=M[GRP])
    if "e" in views:
        k.el(id,"tower",P([(0,a),(1.3,a),(1.3,b),(0,b)]),SWATCH[ink],z=.65)
    if "f" in views:
        k.fr(id,"tower",P([(-.65,a),(.65,a),(.65,b),(-.65,b)]),SWATCH[ink],z=1.3)
    if "p" in views:
        k.pl(id,"tower",P([(0,-.65),(1.3,-.65),(1.3,.65),(0,.65)]),SWATCH[ink],z=b)
def blades(k,ink,outline,y0,y1):
    """🍃️ Four blades on the fan bone from one typed outline `(x, z)` in millimetres, turned in quarter steps about the ring axis."""
    for i in range(4):
        c,s=(.7071,-.7071,-.7071,.7071)[i],(.7071,.7071,-.7071,-.7071)[i]
        pts=[(RX+(x-RX)*c-z*s,(x-RX)*s+z*c) for x,z in outline]
        k.ext(f"blade-{i+1}","fan",SWATCH[ink],"top",clockwise([(z/1000,x/1000) for x,z in pts]),y0/1000,y1/1000,material=M[ALU])
        k.pl(f"blade-{i+1}","fan",P(metres(pts)),SWATCH[ink],z=y1/1000)
def slats(k,rows,deep):
    """🪟️ The slats of the four faces as upright strips between the posts, each its own piece on the louvre bone."""
    for i,(y0,y1) in enumerate(rows,1):
        slab(k,f"slat-right-{i}","louvres","W",GRP,(125,1175),(y0,y1),(-650,-650+deep),views="e")
        slab(k,f"slat-left-{i}","louvres","W",GRP,(125,1175),(y0,y1),(650-deep,650),views="")
        slab(k,f"slat-front-{i}","louvres","W",GRP,(1300-deep,1300),(y0,y1),(-525,525),views="f")
        slab(k,f"slat-rear-{i}","louvres","W",GRP,(0,deep),(y0,y1),(-525,525),views="")
def crust(k,high,proud,faces):
    """🧂️ The lime crust of every slat: a toned band along its lower edge with runs `(centre, half width, drop)` hanging into the gap, one piece per slat and face on the louvre bone."""
    for face,at,(a,b),rows in faces:
        for i,(y,runs) in enumerate(rows,1):
            teeth=[p for c,h,d in runs for p in ((c-h,y),(c,y-d),(c+h,y))]
            mark(k,f"crust-{face}-{i}","louvres","L",GRP,face,[(a,y+high),(a,y)]+teeth+[(b,y),(b,y+high)],at,proud)
def posts(k):
    for n,x,z in (("rr",0,-650),("rl",0,525),("fr",1175,-650),("fl",1175,525)):
        slab(k,f"post-{n}","tower","W",GRP,(x,x+125),(600,1080),(z,z+125),views="ef")
def bearers(k,ink):
    slab(k,"bearer-rear-timber","bearer-rear",ink,WOOD,(150,250),(0,100),(-700,700))
    slab(k,"bearer-front-timber","bearer-front",ink,WOOD,(1050,1150),(0,100),(-700,700))
def fine(k):
    bearers(k,"L")
    slab(k,"skid-r","tower","K",GALV,(0,1300),(100,220),(-650,-590))
    slab(k,"skid-l","tower","K",GALV,(0,1300),(100,220),(590,650))
    slab(k,"cross-rear","tower","K",GALV,(0,60),(100,220),(-590,590),views="f")
    slab(k,"cross-front","tower","K",GALV,(1240,1300),(100,220),(-590,590),views="f")
    slab(k,"basin","tower","W",GRP,(0,1300),(220,600),(-650,650))
    slab(k,"louvre-core","tower","K",FILL,(60,1240),(600,1080),(-590,590),views="ef")
    posts(k)
    slats(k,((612,682),(730,800),(848,918),(966,1036)),60)
    crust(k,26,2,(
        ("right",-650,(125,1175),((612,((300,22,34),(760,18,26),(1040,24,38))),(730,((210,20,30),(540,24,40),(930,18,24))),(848,((400,22,36),(690,16,22),(1100,20,32))),(966,((260,18,26),(620,22,38),(880,20,30))))),
        ("ahead",1300,(-525,525),((612,((-380,22,36),(60,18,24),(330,22,32))),(730,((-250,20,28),(150,24,40),(420,16,22))),(848,((-420,18,26),(-60,22,38),(280,20,30))),(966,((-300,22,34),(90,18,24),(390,22,36))))),
        ("left",650,(125,1175),((612,((360,22,34),(900,20,28))),(730,((250,20,30),(760,24,38))),(848,((480,22,36),(1010,18,24))),(966,((330,18,26),(840,22,34))))),
        ("behind",0,(-525,525),((612,((-300,22,32),(240,20,28))),(730,((-120,24,38),(380,18,24))),(848,((-390,20,28),(100,22,36))),(966,((-210,18,26),(310,22,34)))))))
    well(k,"casing","W",460,1080,2150)
    ring(k,"well-lining","tower","K",GRP,TX,460,448,2020,2148,views="p",plan=2.1845,disc=True,role="texture")
    ring(k,"eliminator","tower","L",PVC,TX,448,0,1960,2020,views="p",plan=2.1846,role="texture")
    for i,(x,h) in enumerate(((330,300),(490,410),(650,440),(810,410),(970,300)),1):
        mark(k,f"eliminator-blade-{i}","tower","K",PVC,"top",[(x-8,-h),(x+8,-h),(x+8,h),(x-8,h)],2020,4,plan=2.1847)
    mark(k,"eliminator-lime","tower","W",PVC,"top",[(700,120),(760,60),(900,90),(940,200),(860,290),(740,250)],2024,3,plan=2.1848)
    ring(k,"collar","tower","W",GRP,TX,530,460,2150,2184,plan=2.184,disc=True)
    for i in range(8):
        t=math.radians(22.5+45*i)
        x,z=round(TX+500*math.cos(t)),round(500*math.sin(t))
        slab(k,f"stud-{i+1}","tower","K",GALV,(x-7,x+7),(2184,2209),(z-7,z+7),role="texture")
    for n,x,z in (("rr",20,-605),("rl",20,595),("fr",1200,-605),("fl",1200,595)):
        slab(k,f"lug-{n}","tower","K",GALV,(x,x+80),(2150,2210),(z,z+10))
    mark(k,"shadow-left","tower","K",GRP,"left",[(0,1080),(1300,1080),(1300,2150),(0,2150)],650,4)
    mark(k,"tone-ahead","tower","L",GRP,"ahead",[(-650,1080),(650,1080),(650,2085),(-650,2085)],1300,3)
    mark(k,"hatch","tower","L",GRP,"right",[(400,1370),(900,1370),(900,1770),(400,1770)],-650,12)
    mark(k,"hatch-edge","tower","K",GRP,"right",[(400,1348),(922,1348),(922,1770),(900,1770),(900,1370),(400,1370)],-650,12)
    mark(k,"hatch-latch-rear","tower","K",GALV,"right",[(412,1540),(442,1540),(442,1600),(412,1600)],-662,6)
    mark(k,"hatch-latch-front","tower","K",GALV,"right",[(858,1540),(888,1540),(888,1600),(858,1600)],-662,6)
    mark(k,"lime-line-right","tower","L",GRP,"right",[(0,505),(1300,505),(1300,560),(0,560)],-650,2)
    mark(k,"lime-run-1","tower","L",GRP,"right",[(250,505),(300,505),(284,340)],-650,2)
    mark(k,"lime-run-2","tower","L",GRP,"right",[(610,505),(655,505),(628,395)],-650,2)
    mark(k,"lime-run-3","tower","L",GRP,"right",[(980,505),(1040,505),(1004,300)],-650,2)
    mark(k,"lime-line-ahead","tower","L",GRP,"ahead",[(-650,505),(650,505),(650,560),(-650,560)],1300,2)
    mark(k,"lime-run-overflow","tower","L",GRP,"ahead",[(-378,505),(-322,505),(-346,290)],1300,2)
    pen(k,"chalk-1","tower","K",GRP,"210,2140,-651,9 216,1905,-651,0",views="e")
    pen(k,"chalk-2","tower","K",GRP,"555,2140,-651,8 560,1990,-651,0",views="e")
    pen(k,"chalk-3","tower","K",GRP,"1085,2140,-651,10 1092,1840,-651,0",views="e")
    mark(k,"moss","tower","D",GRP,"top",[(18,-632),(250,-632),(292,-560),(180,-520),(120,-420),(18,-380)],2150,3)
    stub(k,"spray-stub","tower","W",PVC,"1300,1840,0,30 1380,1840,0,30")
    stub(k,"spray-cap","tower","K",PVC,"1380,1840,0,50 1395,1840,0,50")
    stub(k,"outlet-stub","tower","W",PVC,"1300,320,300,45 1400,320,300,45")
    stub(k,"outlet-blank","tower","K",GALV,"1400,320,300,100 1416,320,300,100")
    stub(k,"overflow-stub","tower","W",PVC,"1300,540,-350,30 1360,540,-350,30")
    stub(k,"make-up-stub","tower","K",PVC,"1300,540,480,16 1350,540,480,16")
    ring(k,"ring-flange","fan-ring","K",GRP,RX,530,462,0,10)
    cone(k,"ring-shell","fan-ring","W",GRP,RX,[(10,470),(10,478),(304,500),(304,492)])
    cone(k,"ring-inside","fan-ring","L",GRP,RX,[(10,462),(10,470),(300,492),(300,484)],role="texture",views="")
    cone(k,"ring-dirt","fan-ring","K",GRP,RX,[(10,478),(10,483),(62,487),(62,482)],role="texture",over=.014)
    k.pl("ring-shell","fan-ring",P(band(RX,500,484)),"white",role="texture",z=.304)
    pen(k,"dirt-run-1","fan-ring","K",GRP,"1830,300,-418,9 1836,120,-404,0",views="e",over={"e":.502})
    pen(k,"dirt-run-2","fan-ring","K",GRP,"2260,300,-470,8 2258,170,-462,0",views="e",over={"e":.502})
    pen(k,"dirt-run-3","fan-ring","K",GRP,"2520,300,-262,8 2512,150,-256,0",views="ef",over={"e":.502,"f":2.602})
    pen(k,"dirt-run-4","fan-ring","K",GRP,"2555,300,214,9 2546,100,209,0",views="f",over={"f":2.602})
    ring(k,"motor","fan-ring","D",PAINT,RX,90,0,100,272,views="p")
    slab(k,"terminal-box","fan-ring","W",PAINT,(2060,2140),(160,230),(85,140),views="p")
    slab(k,"bridge-r","fan-ring","W",GALV,(1616,2584),(272,292),(-90,-50),views="p")
    slab(k,"bridge-l","fan-ring","W",GALV,(1616,2584),(272,292),(50,90),views="p")
    ring(k,"fan-hub","fan","W",ALU,RX,70,0,45,100,views="p")
    blades(k,"L",[(2165,-42),(2528,-98),(2540,48),(2165,40)],58,72)
    ring(k,"guard-ring","fan-ring","K",GALV,RX,280,270,306,316,views="p",role="texture")
    ring(k,"guard-rim","fan-ring","K",GALV,RX,500,490,304,320,views="ef")
    slab(k,"guard-rod-x","fan-ring","K",GALV,(1600,2600),(312,320),(-5,5),views="p",role="texture")
    slab(k,"guard-rod-z","fan-ring","K",GALV,(2095,2105),(312,320),(-500,500),views="p",role="texture")
def medium(k):
    bearers(k,"L")
    slab(k,"skid-frame","tower","K",GALV,(0,1300),(100,220),(-650,650))
    slab(k,"basin","tower","W",GRP,(0,1300),(220,600),(-650,650))
    slab(k,"louvre-core","tower","K",FILL,(50,1250),(600,1080),(-600,600),views="ef")
    posts(k)
    slats(k,((652,742),(795,885),(938,1028)),50)
    crust(k,34,4,(
        ("right",-650,(125,1175),((652,((330,32,46),(940,30,40))),(795,((560,34,48),)),(938,((250,30,42),(820,32,46))))),
        ("ahead",1300,(-525,525),((652,((-300,32,44),(260,30,40))),(795,((40,34,48),)),(938,((-180,30,42),(360,32,46))))),
        ("left",650,(125,1175),((652,((700,32,44),)),(795,((380,32,46),)),(938,((900,30,42),)))),
        ("behind",0,(-525,525),((652,((-200,32,44),)),(795,((250,32,46),)),(938,((-60,30,42),))))))
    well(k,"casing","W",460,1080,2150)
    ring(k,"well-lining","tower","K",GRP,TX,460,440,2020,2146,views="p",plan=2.1845,disc=True,role="texture")
    ring(k,"eliminator","tower","L",PVC,TX,440,0,1950,2020,views="p",plan=2.1846,role="texture")
    for i,(x,h) in enumerate(((430,370),(650,430),(870,370)),1):
        mark(k,f"eliminator-blade-{i}","tower","K",PVC,"top",[(x-12,-h),(x+12,-h),(x+12,h),(x-12,h)],2020,6,plan=2.1847)
    ring(k,"collar","tower","W",GRP,TX,530,460,2150,2185,plan=2.184,disc=True)
    for n,x,z in (("rr",20,-610),("rl",20,590),("fr",1200,-610),("fl",1200,590)):
        slab(k,f"lug-{n}","tower","K",GALV,(x,x+80),(2150,2210),(z,z+20))
    mark(k,"shadow-left","tower","K",GRP,"left",[(0,1080),(1300,1080),(1300,2150),(0,2150)],650,6)
    mark(k,"tone-ahead","tower","L",GRP,"ahead",[(-650,1080),(650,1080),(650,2080),(-650,2080)],1300,5)
    mark(k,"hatch","tower","L",GRP,"right",[(400,1370),(900,1370),(900,1770),(400,1770)],-650,15)
    mark(k,"hatch-edge","tower","K",GRP,"right",[(400,1348),(922,1348),(922,1770),(900,1770),(900,1370),(400,1370)],-650,15)
    mark(k,"lime-line-right","tower","L",GRP,"right",[(0,490),(1300,490),(1300,560),(0,560)],-650,4)
    mark(k,"lime-run-1","tower","L",GRP,"right",[(260,490),(335,490),(300,330)],-650,4)
    mark(k,"lime-run-2","tower","L",GRP,"right",[(960,490),(1040,490),(1004,290)],-650,4)
    mark(k,"lime-line-ahead","tower","L",GRP,"ahead",[(-650,490),(650,490),(650,560),(-650,560)],1300,4)
    pen(k,"chalk-1","tower","K",GRP,"215,2140,-651,20 222,1880,-651,0",views="e")
    pen(k,"chalk-2","tower","K",GRP,"1080,2140,-651,20 1090,1820,-651,0",views="e")
    mark(k,"moss","tower","D",GRP,"top",[(20,-630),(270,-630),(290,-540),(150,-480),(20,-370)],2150,5)
    stub(k,"spray-stub","tower","K",PVC,"1300,1840,0,30 1395,1840,0,30")
    stub(k,"outlet-stub","tower","W",PVC,"1300,320,300,45 1396,320,300,45")
    stub(k,"outlet-blank","tower","K",GALV,"1396,320,300,100 1416,320,300,100")
    ring(k,"ring-flange","fan-ring","K",GRP,RX,530,460,0,20)
    cone(k,"ring-shell","fan-ring","W",GRP,RX,[(20,465),(20,480),(302,500),(302,485)])
    cone(k,"ring-inside","fan-ring","L",GRP,RX,[(20,455),(20,465),(298,485),(298,475)],role="texture",views="")
    k.pl("ring-shell","fan-ring",P(band(RX,500,475)),"white",role="texture",z=.302)
    pen(k,"dirt-run-1","fan-ring","K",GRP,"1840,298,-420,20 1848,90,-404,0",views="e",over={"e":.502})
    pen(k,"dirt-run-2","fan-ring","K",GRP,"2530,298,-250,20 2518,110,-244,0",views="ef",over={"e":.502,"f":2.602})
    ring(k,"motor","fan-ring","D",PAINT,RX,95,0,100,270,views="p")
    slab(k,"bridge","fan-ring","W",GALV,(1622,2578),(270,292),(-45,45),views="p")
    ring(k,"fan-hub","fan","W",ALU,RX,75,0,45,100,views="p")
    blades(k,"L",[(2170,-45),(2525,-105),(2540,55),(2170,45)],55,75)
    ring(k,"guard-ring","fan-ring","K",GALV,RX,280,260,302,320,views="p",role="texture")
    ring(k,"guard-rim","fan-ring","K",GALV,RX,500,480,302,320)
    slab(k,"guard-rod-z","fan-ring","K",GALV,(2090,2110),(304,320),(-495,495),views="p",role="texture")
def coarse(k):
    bearers(k,"L")
    slab(k,"skid-frame","tower","K",GALV,(0,1300),(100,220),(-650,650))
    slab(k,"basin","tower","W",GRP,(0,1300),(220,600),(-650,650))
    slab(k,"louvre-core","tower","K",FILL,(40,1260),(600,1080),(-610,610),views="ef")
    posts(k)
    slats(k,((690,800),(880,990)),40)
    well(k,"casing","W",460,1080,2184)
    ring(k,"well-floor","tower","K",PVC,TX,460,0,1940,2000,views="p",plan=2.1845,role="texture")
    mark(k,"shadow-left","tower","K",GRP,"left",[(0,1080),(1300,1080),(1300,2184),(0,2184)],650,12)
    mark(k,"tone-ahead","tower","L",GRP,"ahead",[(-650,1080),(650,1080),(650,2060),(-650,2060)],1300,10)
    stub(k,"outlet-stub","tower","K",GALV,"1300,320,300,100 1416,320,300,100")
    stub(k,"spray-stub","tower","K",PVC,"1300,1840,0,35 1395,1840,0,35")
    ring(k,"ring-flange","fan-ring","K",GRP,RX,530,450,0,40)
    cone(k,"ring-shell","fan-ring","W",GRP,RX,[(40,450),(40,485),(280,500),(280,465)])
    k.pl("ring-shell","fan-ring",P(band(RX,500,465)),"white",role="texture",z=.28)
    ring(k,"guard-hoop","fan-ring","K",GALV,RX,500,465,280,320)
    slab(k,"bridge","fan-ring","W",GALV,(1640,2560),(250,290),(-50,50),views="p")
    ring(k,"fan-hub","fan","K",ALU,RX,80,0,40,100,views="p",plan=.2905)
    blades(k,"W",[(2180,-50),(2520,-115),(2540,65),(2180,50)],50,80)
def sign(k):
    bearers(k,"K")
    slab(k,"basin","tower","W",GRP,(0,1300),(100,600),(-650,650))
    slab(k,"louvre-band","louvres","K",GRP,(0,1300),(600,1080),(-650,650))
    well(k,"casing","W",450,1080,2184)
    ring(k,"well-floor","tower","K",PVC,TX,450,0,1930,2005,views="p",plan=2.1845,role="texture")
    mark(k,"shadow-left","tower","K",GRP,"left",[(0,1080),(1300,1080),(1300,2184),(0,2184)],650,25)
    slab(k,"outlet-block","tower","K",GALV,(1300,1416),(220,420),(200,400))
    cone(k,"ring-shell","fan-ring","W",GRP,RX,[(0,450),(0,530),(245,530),(245,450)])
    ring(k,"guard-hoop","fan-ring","K",GALV,RX,530,450,245,320)
    slab(k,"bridge","fan-ring","K",GALV,(1650,2550),(200,280),(-90,90),views="p",plan=.3205)
def figure(k,s):
    {"50":fine,"100":medium,"200":coarse,"500":sign}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)

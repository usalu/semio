"""🥶 Two dismantled chilled beams lie face up on two bearers with foam between them: white cases under hard black cast shadows, the upper one open with a toned fin coil in a black trough and its slotted plate standing up like a lid."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-active-chilled-beam"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["painted-steel","perforated-steel","galvanised-steel","zinc-plated-steel","aluminium-fin","copper","cap-plastic","epdm","aluminium-tape","aluminium","softwood","pe-foam"]
NOTES=text("Two dismantled chilled beams lie face up on two bearers with foam between them: white cases under hard black cast shadows, the upper one open with a toned fin coil in a black trough and its slotted plate standing up like a lid.","Zwei ausgebaute Kühlbalken liegen mit der Sichtseite nach oben auf zwei Lagerhölzern, dazwischen Schaumstoff: weiße Gehäuse unter harten schwarzen Schlagschatten, das obere offen mit getöntem Lamellenregister in schwarzer Wanne und dem geschlitzten Blech wie ein hochgestellter Deckel.")
DECISIONS=bilingual_decisions([
["White cases with a black cast shadow and a toned far end; open trough with plenum, two guide plates, toned coil with fin strokes and a patch of bent fins, copper headers and capped stubs; hollow spigot with seal and tape remnant; plate with six black slots, a cut shadow and dots for the perforation; cut rods, type plate and dust strokes.","Weiße Gehäuse mit schwarzem Schlagschatten und getöntem hinteren Ende; offene Wanne mit Luftkasten, zwei Leitblechen, getöntem Register mit Lamellenstrichen und einem Fleck verbogener Lamellen, Kupfersammlern und verschlossenen Stutzen; hohler Luftstutzen mit Dichtung und Klebebandrest; Blech mit sechs schwarzen Schlitzen, geschnittenem Schatten und Punkten für die Lochung; gekappte Stangen, Typenschild und Staubstriche."],
["The same open trough with nine fin strokes and one bent patch, stub and cap as one black cylinder, bracket and rod as one block, nine large dots on the plate.","Dieselbe offene Wanne mit neun Lamellenstrichen und einem verbogenen Fleck, Stutzen und Kappe als ein schwarzer Zylinder, Halter und Stange als ein Klotz, neun große Punkte auf dem Blech."],
["White shells with one black band each, a toned coil in a black trough, a white plate with two black slot lines, black spigots, foam and bearers.","Weiße Schalen mit je einem schwarzen Band, ein getöntes Register in schwarzer Wanne, ein weißes Blech mit zwei schwarzen Schlitzlinien, schwarze Stutzen, Schaumstoffe und Lagerhölzer."],
["Two white slabs on black blocks, a white coil strip in a black field and the white plate standing open.","Zwei weiße Platten auf schwarzen Klötzen, ein weißer Registerstreifen in schwarzem Feld und das weiße offene Blech."]],
["True length, width and height of the stack; at 1:50 and 1:100 the sheet walls are 30 mm thick and the slots stand slightly further from the plate edge so that they print; at 1:500 plate, spigots, foam and bearers are widened.","Wahre Länge, Breite und Höhe des Stapels; in 1:50 und 1:100 sind die Blechwände 30 mm dick und die Schlitze etwas weiter vom Blechrand entfernt, damit sie drucken; in 1:500 sind Blech, Stutzen, Schaumstoff und Lagerhölzer verbreitert."],
["Single nozzles, tubes inside the fin pack and cap rivets; the lower beam is a closed body because its plate does not open.","Einzelne Düsen, Rohre im Lamellenpaket und Nieten der Endkappen; der untere Balken ist ein geschlossener Körper, weil sein Blech sich nicht öffnet."])
VOLUME_DECISIONS=DECISIONS
ORIGIN={"bearers":(0,0),"foam":(0,290),"beam-a":(0,185),"beam-b":(0,475),"plate-b":(-270,580)}
PLANE={"w":"side","v":"top","u":"front"}
def cut(k,id,bone,ink,slot,sweep,pts,lo,hi,role="body",hole=None,views="efp",el=None):
    """🔪️ One extrusion typed in millimetres of its bone: `w` sweeps an outline (u, v) along the beam, `v` an outline (u, w) out of the face, `u` an outline (v, w) out of the side; on a beam v counts from the back panel."""
    back=105 if bone in ("beam-a","beam-b") else 0
    shift={"w":(0,back),"v":(0,0),"u":(back,0)}[sweep]
    loc=[((a-shift[0])/1000,(b-shift[1])/1000) for a,b in pts]
    if sweep=="v":
        lo,hi=lo-back,hi-back
    lo,hi=lo/1000,hi/1000
    turned=bone=="plate-b"
    if k.m:
        order=lambda ring:(lambda r:r if sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(r,r[1:]+r[:1]))>0 else r[::-1])([(b,a) if sweep=="v" else (a,b) for a,b in ring])
        o=ORIGIN[bone]
        extra={"holes":[order([((a-shift[0])/1000,(b-shift[1])/1000) for a,b in hole])[::-1]]} if hole else {}
        k.m.ext(id,bone,SWATCH[ink],PLANE[sweep],order(loc),lo,hi,centre=(o[0]/1000,o[1]/1000+k.lift[1],0),rot=[("z",100)] if turned else (),material=M[slot],role=role,**extra)
    if k.a:
        us=[p[0] for p in loc] if sweep!="u" else [lo,hi]
        vs={"w":[p[1] for p in loc],"u":[p[0] for p in loc],"v":[lo,hi]}[sweep]
        ws=[lo,hi] if sweep=="w" else [p[1] for p in loc]
        x,y=ORIGIN[bone][0]/1000,ORIGIN[bone][1]/1000
        depth={"e":-min(ws) if el is None else el,"f":x-min(vs) if turned else x+max(us),"p":1.1-min(vs) if turned else y+max(vs)}
        for v,name in (("e","elevation"),("f","front"),("p","plan")):
            if v in views:
                shape=P(loc)
                shape.kind="local"
                k.a.add(name,id,bone,shape,SWATCH[ink],role=role,z=round(depth[v],5),solid={"kind":"extruded","sweep":sweep,"z0":round(lo,5),"z1":round(hi,5)})
def rect(a0,a1,b0,b1):
    return [(a0,b0),(a1,b0),(a1,b1),(a0,b1)]
def ring(u,v,r,n=20):
    return [(u+r*math.cos(math.tau*i/n),v+r*math.sin(math.tau*i/n)) for i in range(n)]
def ink(k,id,bone,colour,slot,a,b,r,t=0,role="texture"):
    """🖌️ A tapered stroke between two points (u, v, w) of the bone in millimetres."""
    back=105 if bone in ("beam-a","beam-b") else 0
    p,q=[(u/1000,(v-back)/1000,w/1000) for u,v,w in (a,b)]
    x,y=ORIGIN[bone][0]/1000,ORIGIN[bone][1]/1000
    front,top=(x+max(-p[1],-q[1]),1.1+max(-p[1],-q[1])) if bone=="plate-b" else (x+max(p[0],q[0]),y+max(p[1],q[1]))
    k.cone(id,bone,SWATCH[colour],p,q,r/1000,t/1000,z=(-min(p[2],q[2])+r/1000,front+r/1000,top+r/1000),local=True,role=role,material=M[slot])
def dots(k,prefix,bone,slot,v0,v1,spots):
    """⚫️ Round holes of the perforation, typed as (u, w, radius)."""
    for n,(u,w,r) in enumerate(spots,1):
        half=[(u+r*math.cos(math.tau*i/10),w+r*math.sin(math.tau*i/10)) for i in range(10)]
        cut(k,f"{prefix}-{n}",bone,"K",slot,"v",half,v0,v1,role="texture")
def aids(k,s,colour):
    for n,w in (("right",-900),("left",900)):
        cut(k,f"bearer-{n}","bearers",colour[0],10,"w",rect(-350,350,0,80),w-40,w+40)
        cut(k,f"foam-{n}","foam",colour[1],11,"w",rect(-300,300,0,80),w-50,w+50)
        if s in ("50","100"):
            cut(k,f"bearer-end-{n}","bearers","L",10,"u",rect(0,80,w-40,w+40),350,352,role="texture")
    if s=="50":
        ink(k,"grain-1","bearers","K",10,(-330,52,-941),(-60,60,-941),6)
        ink(k,"grain-2","bearers","K",10,(320,26,-941),(20,20,-941),6)
        for n,(u,v,r) in enumerate(((-235,52,11),(-170,24,8),(-60,60,8),(48,20,10),(150,54,8),(228,30,12)),1):
            cut(k,f"foam-pore-{n}","foam","K",11,"w",ring(u,v,r,10),-952,-950,role="texture")
def common(k,s,c,bone):
    """🧱️ What both beams show outside at 1:50 and 1:100: toned far end, spigot, stubs, brackets, back seams and type plate."""
    fine=s=="50"
    cut(k,f"{c}-end-shade",bone,"D",0,"w",rect(-298,298,2,208),1500,1503,role="texture")
    cut(k,f"{c}-spigot",bone,"W",2,"w",ring(0,65.5,62.5),-1560,-1500,hole=ring(0,65.5,46))
    cut(k,f"{c}-spigot-mouth",bone,"K",2,"w",ring(0,65.5,46),-1506,-1503,role="texture",views="e",el=1.561)
    if fine:
        cut(k,f"{c}-seal",bone,"K",7,"w",ring(0,65.5,67),-1545,-1533,hole=ring(0,65.5,62))
    for n,(u,q) in enumerate(((-110,166),(110,189)),1):
        if fine:
            cut(k,f"{c}-stub-{n}",bone,"K",5,"w",ring(u,q,8,12),-1553,-1392 if c=="b" else -1500)
            cut(k,f"{c}-stub-cap-{n}",bone,"K",6,"w",ring(u,q,13,12),-1565,-1541)
        else:
            cut(k,f"{c}-stub-{n}",bone,"K",5,"w",ring(u,q,15,10),-1565,-1500)
    for n,w in ((1,-1000),(2,1000)):
        for side,t in (("left",1),("right",-1)):
            span=lambda a,b,q0,q1:rect(*sorted((t*a,t*b)),q0,q1)
            if fine:
                cut(k,f"{c}-bracket-{n}-{side}",bone,"K",2,"w",span(300,325,0,10),w-20,w+20)
                cut(k,f"{c}-rod-{n}-{side}",bone,"K",3,"w",span(307,317,-50,20),w-5,w+5)
            else:
                cut(k,f"{c}-bracket-{n}-{side}",bone,"K",2,"w",span(300,325,0,20),w-20,w+20)
                cut(k,f"{c}-rod-{n}-{side}",bone,"K",3,"w",span(303,321,-50,0),w-9,w+9)
    if c=="b":
        cut(k,"b-back-skin",bone,"W",0,"v",rect(-296,296,-1496,1496),-1,0,role="texture")
    cut(k,f"{c}-right-shade",bone,"K",0,"u",[(208,-1498),(208,1440),(164,1350),(178,-1498)],-302,-300,role="texture")
    half=6 if fine else 11
    for side,u in (("left",110),("right",-110)):
        cut(k,f"{c}-back-seam-{side}",bone,"K",0,"v",rect(u-half,u+half,-1485,1485),-3,-1 if c=="b" else 0,role="texture")
    cut(k,f"{c}-type-plate",bone,"K",9,"u",rect(82,132,-1300,-1200),300,303,role="texture")
    if fine:
        cut(k,f"{c}-type-line-1",bone,"W",9,"u",rect(110,120,-1288,-1212),303,304,role="texture")
        cut(k,f"{c}-type-line-2",bone,"W",9,"u",rect(92,102,-1288,-1242),303,304,role="texture")
def lower(k,s):
    """⬇️ The closed lower beam; the hard shadow of the upper one falls on the top of its side."""
    fine=s=="50"
    cut(k,"a-case","beam-a","W",0,"w",rect(-300,300,0,210),-1500,1500)
    cut(k,"a-cast-shadow","beam-a","K",0,"u",[(208,-1440),(208,1498),(156,1498),(170,-1360)],300,302,role="texture")
    cut(k,"a-plate-shade","beam-a","L",1,"v",[(205,-1470),(205,1470),(-40,1470),(120,-1470)],210,211,role="texture")
    half=10 if fine else 13
    for side,u in (("latch",236),("hinge",-236)):
        for n,(a,b) in enumerate(((-1440,-520),(-460,460),(520,1440)),1):
            cut(k,f"a-slot-{side}-{n}","beam-a","K",1,"v",rect(u-half,u+half,a,b),211,213,role="texture")
    common(k,s,"a","beam-a")
    if fine:
        cut(k,"a-tape","beam-a","W",8,"w",[(-52,20),(-74,2),(-88,-22),(-72,-30),(-60,-8),(-40,10)],-1530,-1506)
        ink(k,"a-end-scratch-1","beam-a","K",0,(150,60,-1501),(250,120,-1501),5)
        ink(k,"a-end-scratch-2","beam-a","K",0,(186,56,-1501),(262,102,-1501),5)
        for n,(w,q) in enumerate(((-1080,96),(-1042,60),(-1006,84),(560,104),(598,72),(636,50),(676,90)),1):
            ink(k,f"a-right-dust-{n}","beam-a","K",0,(-302,160,w),(-302,q,w+8),6)
        for n,(w,q) in enumerate(((-880,92),(-840,60),(-802,82),(-764,110),(310,80),(350,50),(388,74),(428,104)),1):
            ink(k,f"a-dust-{n}","beam-a","K",0,(302,150,w),(302,q,w-8),6)
    else:
        for n,(w,q) in enumerate(((-860,60),(-790,90),(330,50),(400,84)),1):
            ink(k,f"a-dust-{n}","beam-a","K",0,(302,140,w),(302,q,w-10),10)
def upper(k,s):
    """⬆️ The open upper beam: four walls and a floor, the plenum, two guide plates and the coil."""
    fine=s=="50"
    cut(k,"b-back","beam-b","W",0,"w",rect(-270,270,0,20),-1470,1470)
    cut(k,"b-side-left","beam-b","W",0,"w",rect(270,300,0,210),-1470,1470)
    cut(k,"b-side-right","beam-b","W",0,"w",rect(-300,-270,0,210),-1470,1470)
    cut(k,"b-cap-connection","beam-b","W",0,"w",rect(-300,300,0,210),-1500,-1470)
    cut(k,"b-cap-plain","beam-b","W",0,"w",rect(-300,300,0,210),1470,1500)
    cut(k,"b-floor-shade","beam-b","K",0,"v",rect(-270,270,-1470,1470),20,22,role="texture")
    cut(k,"b-plenum","beam-b","D",2,"w",rect(-110,110,22,130),-1470,1470)
    cut(k,"b-guide-left","beam-b","W",2,"w",[(152,146),(222,180),(222,192),(152,158)],-1470,1470)
    cut(k,"b-guide-right","beam-b","D",2,"w",[(-152,146),(-222,180),(-222,192),(-152,158)],-1470,1470)
    cut(k,"b-coil","beam-b","L",4,"w",rect(-140,140,148,190),-1360,1360)
    cut(k,"b-ground-shade","beam-b","K",0,"u",[(2,-1410),(2,1498),(46,1498),(32,-1300)],300,302,role="texture")
    common(k,s,"b","beam-b")
    if fine:
        cut(k,"b-header","beam-b","K",5,"u",rect(168,188,-1402,-1382),-122,122)
        for n,u in enumerate((-110,-55,0,55,110),1):
            ink(k,f"b-bend-{n}","beam-b","K",5,(u,178,1360),(u,178,1404),9,7,role="body")
        rows=((-1335,130,-135),(-1310,132,-60),(-1285,134,20),(-1255,132,-110),(-1190,133,10),(-1090,132,60),(-930,133,-40),(-905,134,50),(-720,132,30),(-480,133,-90),(-455,134,0),(-430,132,70),(-180,133,40),(60,134,-20),(85,132,60),(250,133,30),(820,132,-60),(850,134,20),(1010,133,40),(1120,132,-30),(1185,134,-100),(1240,132,0),(1280,133,-120),(1310,134,-40),(1336,132,-134))
        for n,(w,a,b) in enumerate(rows,1):
            ink(k,f"b-fin-{n}","beam-b","K",4,(a,191,w),(b,191,w),6)
        cut(k,"b-bent-fins","beam-b","D",4,"v",[(-30,470),(20,352),(92,350),(74,430),(96,520),(70,622),(24,610),(18,712),(-24,704),(-40,590)],190,192,role="texture")
        for n,(u,w,x,z) in enumerate(((78,372,8,402),(70,430,-18,478),(82,512,6,520),(64,560,-28,606),(14,640,-26,622),(12,692,-20,664)),1):
            ink(k,f"b-bent-stroke-{n}","beam-b","K",4,(u,193,w),(x,193,z),7)
        for n,w in enumerate((-1200,0,1200),1):
            cut(k,f"b-hinge-{n}","beam-b","K",3,"w",ring(-276,212,8,10),w-25,w+25)
        ink(k,"b-end-scratch-1","beam-b","K",0,(170,140,-1501),(262,176,-1501),5)
        ink(k,"b-end-scratch-2","beam-b","K",0,(-262,34,-1501),(-140,46,-1501),5)
        cut(k,"b-tape","beam-b","W",8,"w",[(50,112),(66,128),(90,130),(92,116),(74,112),(62,100)],-1530,-1506)
        for n,(w,q) in enumerate(((-752,140),(-712,112),(-672,132),(-630,156),(-250,120),(-212,96),(-172,128),(520,140),(560,104),(600,122),(640,150),(1180,130),(1220,108),(1262,142)),1):
            ink(k,f"b-dust-{n}","beam-b","K",0,(301,192,w),(301,q,w-8),6)
        for n,(w,q) in enumerate(((-640,72),(-600,48),(-560,90),(-522,110),(880,88),(920,56),(960,80)),1):
            ink(k,f"b-right-dust-{n}","beam-b","K",0,(-302,160,w),(-302,q,w+8),6)
        ink(k,"b-back-scratch-1","beam-b","K",0,(-210,-2,-820),(-140,-2,-520),7)
        ink(k,"b-back-scratch-2","beam-b","K",0,(-180,-2,-860),(-130,-2,-640),7)
        ink(k,"b-back-scratch-3","beam-b","K",0,(230,-2,420),(160,-2,760),7)
    else:
        for n,(w,a,b) in enumerate(((-1300,128,-100),(-1220,128,0),(-960,128,40),(-520,128,-60),(-440,128,30),(120,128,20),(940,128,-20),(1210,128,30),(1300,128,-110)),1):
            ink(k,f"b-fin-{n}","beam-b","K",4,(a,192,w),(b,192,w),11)
        cut(k,"b-bent-fins","beam-b","D",4,"v",[(-40,470),(20,340),(100,350),(80,520),(96,640),(20,720),(-30,700)],190,193,role="texture")
        for n,(w,q) in enumerate(((-720,100),(-640,130),(560,96),(630,126)),1):
            ink(k,f"b-dust-{n}","beam-b","K",0,(302,190,w),(302,q,w-10),10)
def plate(k,s):
    """🚪️ The perforated plate on its hinge: u up the plate, negative v towards the coil."""
    fine=s=="50"
    if fine:
        cut(k,"b-plate","plate-b","W",1,"w",rect(0,540,-6,0),-1497,1497)
        for name,u in (("hinge",0),("latch",530)):
            cut(k,f"b-plate-fold-{name}","plate-b","K",1,"w",rect(u,u+10,-18,-6),-1497,1497,role="texture")
        for name,w in (("connection",-1497),("plain",1487)):
            cut(k,f"b-plate-fold-{name}","plate-b","K",1,"w",rect(10,530,-18,-6),w,w+10,role="texture")
    else:
        cut(k,"b-plate","plate-b","W",1,"w",rect(0,540,-18,0),-1497,1497)
    inner=-6 if fine else -18
    cut(k,"b-plate-shade","plate-b","L",1,"v",[(66,1476),(474,1476),(474,560),(66,-120)],inner-2,inner,role="texture")
    cut(k,"b-plate-core","plate-b","D",1,"v",[(66,1476),(474,1476),(474,1370),(66,1200)],inner-3,inner-2,role="texture")
    cut(k,"b-plate-back-shade","plate-b","L",1,"v",[(474,-1470),(474,1470),(230,1470),(390,-1470)],0,1,role="texture")
    half=10 if fine else 13
    for side,u in (("hinge",36),("latch",504)):
        for n,(a,b) in enumerate(((-1440,-520),(-460,460),(520,1440)),1):
            cut(k,f"b-slot-{side}-{n}","plate-b","K",1,"v",rect(u-half,u+half,a,b),inner-2,2,role="texture")
    if fine:
        dots(k,"b-hole","plate-b",1,inner-3,inner-2,((110,-100,14),(110,-160,12),(110,-220,10),(110,-280,8),(110,-340,6),(185,24,14),(185,-36,12),(185,-96,10),(185,-156,8),(185,-216,6),(260,148,14),(260,88,12),(260,28,10),(260,-32,8),(260,-92,6),(335,274,14),(335,214,12),(335,154,10),(335,94,8),(335,34,6),(410,400,14),(410,340,12),(410,280,10),(410,220,8),(410,160,6)))
        for n,(u,w,e) in enumerate(((52,-1240,104),(52,-1200,142),(52,-1160,118),(52,-1120,88),(52,-760,96),(52,-720,126),(52,-682,90),(488,-1010,436),(488,-970,398),(488,-930,424),(488,-890,452),(488,-300,440),(488,-262,412),(488,-222,448)),1):
            ink(k,f"b-plate-dust-{n}","plate-b","K",1,(u,inner-1,w),(e,inner-1,w-6),6)
    else:
        dots(k,"b-hole","plate-b",1,inner-3,inner-2,((130,-90,22),(130,-180,17),(130,-265,12),(240,90,22),(240,0,17),(240,-85,12),(350,270,22),(350,180,17),(350,95,12)))
def coarse(k):
    aids(k,"200","KK")
    for c,bone in (("a","beam-a"),("b","beam-b")):
        cut(k,f"{c}-spigot",bone,"K",2,"w",ring(0,66,64,14),-1560,-1500)
        cut(k,f"{c}-end-shade",bone,"K",0,"w",rect(-296,296,4,206),1500,1508,role="texture")
        for n,w in ((1,-1000),(2,1000)):
            cut(k,f"{c}-bracket-{n}-left",bone,"K",2,"w",rect(300,330,-30,30),w-30,w+30)
            cut(k,f"{c}-bracket-{n}-right",bone,"K",2,"w",rect(-330,-300,-30,30),w-30,w+30)
        cut(k,f"{c}-right-shade",bone,"K",0,"u",[(206,-1496),(206,1420),(146,1300),(162,-1496)],-308,-300,role="texture")
    cut(k,"b-back-skin","beam-b","W",0,"v",rect(-294,294,-1494,1494),-6,0,role="texture")
    cut(k,"a-case","beam-a","W",0,"w",rect(-300,300,0,210),-1500,1500)
    cut(k,"a-cast-shadow","beam-a","K",0,"u",[(206,-1420),(206,1496),(140,1496),(156,-1300)],300,308,role="texture")
    cut(k,"a-slot-latch","beam-a","K",1,"v",rect(200,245,-1430,1430),210,218,role="texture")
    cut(k,"a-slot-hinge","beam-a","K",1,"v",rect(-245,-200,-1430,1430),210,218,role="texture")
    cut(k,"b-back","beam-b","W",0,"w",rect(-255,255,0,30),-1450,1450)
    cut(k,"b-side-left","beam-b","W",0,"w",rect(255,300,0,210),-1450,1450)
    cut(k,"b-side-right","beam-b","W",0,"w",rect(-300,-255,0,210),-1450,1450)
    cut(k,"b-cap-connection","beam-b","W",0,"w",rect(-300,300,0,210),-1500,-1450)
    cut(k,"b-cap-plain","beam-b","W",0,"w",rect(-300,300,0,210),1450,1500)
    cut(k,"b-floor-shade","beam-b","K",0,"v",rect(-255,255,-1450,1450),30,38,role="texture")
    cut(k,"b-coil","beam-b","L",4,"w",rect(-140,140,60,180),-1340,1340)
    cut(k,"b-plate","plate-b","W",1,"w",rect(0,540,-30,0),-1497,1497)
    for side,u in (("hinge",62),("latch",478)):
        cut(k,f"b-slot-{side}","plate-b","K",1,"v",rect(u-22,u+22,-1430,1430),-38,6,role="texture")
def sign(k):
    for n,w in (("right",-900),("left",900)):
        cut(k,f"bearer-{n}","bearers","K",10,"w",rect(-350,350,0,80),w-75,w+75)
        cut(k,f"foam-{n}","foam","K",11,"w",rect(-300,300,0,80),w-75,w+75)
    cut(k,"a-case","beam-a","W",0,"w",rect(-300,300,0,210),-1500,1500)
    cut(k,"b-case","beam-b","W",0,"w",rect(-300,300,0,210),-1500,1500)
    cut(k,"b-trough","beam-b","K",0,"v",rect(-215,215,-1400,1400),210,218,role="texture")
    cut(k,"b-coil","beam-b","W",4,"v",rect(-90,90,-1260,1260),218,226,role="texture")
    for c in "ab":
        cut(k,f"{c}-spigot",f"beam-{c}","K",2,"w",ring(0,70,70,12),-1575,-1500)
    cut(k,"b-plate","plate-b","W",1,"w",rect(0,540,-75,0),-1500,1500)
def figure(k,s):
    if s in ("50","100"):
        aids(k,s,"WD")
        lower(k,s)
        upper(k,s)
        plate(k,s)
    elif s=="200":
        coarse(k)
    else:
        sign(k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)

"""🌹️ A larch pergola on thin black steel pins: white posts with a black shadow edge, white beams on black knee braces, a comb of toned old rafters with the one white new rafter, and a rambler rose in white scallops with a jagged black underside over the front right corner."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-pergola"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["larch-weathered","larch-new","larch-rot","galv-steel","rose-leaf","rose-petal","rose-cane"]
NOTES=text("A larch pergola on thin black steel pins: white posts with a black shadow edge, white beams on black knee braces, a comb of toned old rafters with the one white new rafter, and a rambler rose in white scallops with a jagged black underside over the front right corner.","Eine Lärchenpergola auf dünnen schwarzen Stahldornen: weiße Pfosten mit schwarzer Schattenkante, weiße Pfetten auf schwarzen Kopfbändern, ein Kamm getönter alter Sparren mit dem einen weißen neuen Sparren und eine Kletterrose in weißen Bogenmassen mit gezackter schwarzer Unterseite über der vorderen rechten Ecke.")
DECISIONS=bilingual_decisions([["White posts with a black shadow plate on black pins, plates and straps with white bolt heads; white beams and toned rafters with cut end corners, the new rafter white, black knee braces; the rotted foot of post B1 black and necked, toned rust blooms behind three straps, drying checks as strokes; the rose as eleven scalloped mounds, white towards the light and toned ahead, over five black spikes, three black canes up post B3 with six pointed sprays, three hanging shoots, ten white blooms on black sepals.","Weiße Pfosten mit schwarzer Schattenscheibe auf schwarzen Dornen, Platten und Laschen mit weißen Bolzenköpfen; weiße Pfetten und getönte Sparren mit gekappten Endecken, der neue Sparren weiß, schwarze Kopfbänder; der morsche Fuß von Pfosten B1 schwarz und eingeschnürt, getönte Rostblüten hinter drei Laschen, Trockenrisse als Striche; die Rose als elf Bogenhügel, zum Licht weiß und nach vorn getönt, über fünf schwarzen Zacken, drei schwarze Triebe an Pfosten B3 mit sechs spitzen Laubbüscheln, drei hängende Triebe, zehn weiße Blüten auf schwarzen Kelchen."],["Posts with shadow plate on a black pin and plate, beams, braces, toned rafters and the white new one; black rotted foot; the rose as six mounds over three black spikes, two canes, three sprays, two hanging shoots, six black bloom dots.","Pfosten mit Schattenscheibe auf schwarzem Dorn und Platte, Pfetten, Kopfbänder, getönte Sparren und der weiße neue; schwarzer morscher Fuß; die Rose als sechs Hügel über drei schwarzen Zacken, zwei Triebe, drei Laubbüschel, zwei hängende Triebe, sechs schwarze Blütenpunkte."],["White posts on black pins, white beams, black braces, black rafters with the white new one, black foot on B1; the rose as five mounds with the tone on the side ahead, one black underside, one black cane, two sprays, three bloom dots.","Weiße Pfosten auf schwarzen Dornen, weiße Pfetten, schwarze Kopfbänder, schwarze Sparren mit dem weißen neuen, schwarzer Fuß an B1; die Rose als fünf Hügel mit dem Ton auf der vorderen Seite, eine schwarze Unterseite, ein schwarzer Trieb, zwei Laubbüschel, drei Blütenpunkte."],["A sign: black posts, beams, braces and five rafters, the rose one white crown of three mounds with one toned plane and a black underside, a black cane wedge with one white spray.","Ein Zeichen: schwarze Pfosten, Pfetten, Kopfbänder und fünf Sparren, die Rose eine weiße Krone aus drei Hügeln mit einer getönten Fläche und schwarzer Unterseite, ein schwarzer Triebkeil mit einem weißen Laubbüschel."]],["True 4.0 m beams on 2.3 m posts, 3.0 m rafters at 0.47 m, timber 2.55 m high; the rose rises 0.35 m over the rafters and overhangs 0.155 m ahead and to the right.","Wahre 4,0-m-Pfetten auf 2,3-m-Pfosten, 3,0-m-Sparren im Abstand von 0,47 m, Holz 2,55 m hoch; die Rose steigt 0,35 m über die Sparren und kragt 0,155 m nach vorn und rechts aus."],["Cogs of the rafters, pegs, single leaves and thorns, initials and tie wires; from 1:100 on straps and bolts, from 1:200 on the shadow plates and plates of the shoes; at 1:500 four of the nine rafters.","Kämme der Sparren, Holznägel, einzelne Blätter und Stacheln, Initialen und Bindedrähte; ab 1:100 Laschen und Bolzen, ab 1:200 die Schattenscheiben und Platten der Schuhe; in 1:500 vier der neun Sparren."])
VOLUME_DECISIONS=DECISIONS
POSTS=(("a1",-1700,1150),("a2",0,1150),("a3",1700,1150),("b1",-1700,-1150),("b2",0,-1150),("b3",1700,-1150))
BRACES=(("a1",-1700,1150,1),("a2l",0,1150,-1),("a2r",0,1150,1),("a3",1700,1150,-1),("b1",-1700,-1150,1),("b2l",0,-1150,-1),("b2r",0,-1150,1),("b3",1700,-1150,-1))
RAFTERS=(-1880,-1410,-940,-470,0,470,940,1410,1880)
def member(k,id,bone,ink,slot,axis,sections,exp=12,role="body",order=(None,None,None)):
    """🪚️ One part from sections `(x, y, z, half, half)` in rest-pose millimetres along `axis` (y: half ahead, half left; x: half up, half left; z: half ahead, half up); the sections keep their typed planes, so a rising centre line gives a raked member. `order` types the paint depth of a view (elevation, front, plan) in metres for a piece that sits on a round mass."""
    cols=_ALONG[axis]
    rows=[((x/1000,y/1000+k.lift[1],z/1000),r/1000,t/1000) for x,y,z,r,t in sections]
    corners=[tuple(p[i]+a*r*cols[0][i]+b*t*cols[1][i] for i in range(3)) for p,r,t in rows for a in (-1,1) for b in (-1,1)]
    auto=(max(-c[2] for c in corners),max(c[0] for c in corners),max(c[1] for c in corners))
    if k.m:
        turn=_quat([[cols[j][i] for j in range(3)] for i in range(3)])
        k.m.put(id,bone,SWATCH[ink],"loft",{"sections":[{"at":list(p),"rx":r,"ry":t,"exponent":exp,"rotation":turn} for p,r,t in rows],"capStart":True,"capEnd":True},role=role,material=M[slot])
    if k.a:
        f=k.frames[bone]
        turn=_quat([[_dot(f[a],cols[j]) for j in range(3)] for a in "uvw"])
        k._shape(tuple(a if typed is None else typed for a,typed in zip(auto,order)),id,bone,SWATCH[ink],role,None,[{"at":k.local(bone,p),"rx":r,"ry":t,"exponent":exp,"rotation":turn} for p,r,t in rows])
def line(k,id,bone,ink,slot,a,b,role="texture",order=(None,None,None)):
    """🖌️ A pen stroke or a cane segment from `a` to `b`, each `(x, y, z, radius)` in millimetres; radius 0 is the tip."""
    p,q=[(x/1000,y/1000+k.lift[1],z/1000) for x,y,z,r in (a,b)]
    r,t=a[3]/1000,b[3]/1000
    auto=(max(r-p[2],t-q[2]),max(p[0]+r,q[0]+t),max(p[1]+r,q[1]+t))
    k.cone(id,bone,SWATCH[ink],p,q,r,t,z=tuple(a if typed is None else typed for a,typed in zip(auto,order)),material=M[slot],role=role)
LEAF=((0,.12),(.22,.8),(.45,1),(.72,.7),(1,.04))
ORDER={}
def lobe(k,id,bone,ink,slot,c,r,order,d3=True):
    """🫧️ One round lobe without a key line: an ellipsoid in the body and its ellipse in every view; centre and semi-axes (ahead, up, left) in millimetres, `order` the paint depth per view."""
    x,y,z=c[0]/1000,c[1]/1000+k.lift[1],c[2]/1000
    a,b,w=(v/1000 for v in r)
    if d3:
        k.ball(id,bone,SWATCH[ink],(x,y,z),(a,b,w),material=M[slot],role="texture")
    k.el(id,bone,E(x,y,a,b),SWATCH[ink],role="texture",z=order[0])
    k.fr(id,bone,E(z,y,w,b),SWATCH[ink],role="texture",z=order[1])
    k.pl(id,bone,E(x,z,a,w),SWATCH[ink],role="texture",z=order[2])
def mass(k,name,bone,lobes,edge,drop):
    """🌿️ One foliage mass from hand-placed lobes `(ink, x, y, z, half ahead, half up, half left)`: the lobes of one mass fuse, so its outline is one scallop with a sharp cusp between two bumps in every view and in the body. In the drawing every lobe lies on a black copy grown by the pen (`edge`), which draws that outline; a black copy moved away from the light by `drop` (ahead, down, left) is the underside, in the drawing and in the body."""
    near=(max(c-z for _,x,y,z,a,b,c in lobes)/1000,max(x+a for _,x,y,z,a,b,c in lobes)/1000,max(y+b for _,x,y,z,a,b,c in lobes)/1000+k.lift[1])
    ORDER[name]=near
    ranks=[sorted(range(len(lobes)),key=lambda i:(lobes[i][6]-lobes[i][3],lobes[i][1]+lobes[i][4],lobes[i][2]+lobes[i][5])[v]) for v in range(3)]
    for i,(ink,x,y,z,a,b,c) in enumerate(lobes):
        lobe(k,f"{name}-{i}-edge",bone,"K",4,(x,y,z),(a+edge,b+edge,c+edge),tuple(v-.004 for v in near),d3=False)
        lobe(k,f"{name}-{i}-under",bone,"K",4,(x+drop[0],y-drop[1],z+drop[2]),(a,b,c),tuple(v-.003 for v in near))
    for i,(ink,x,y,z,a,b,c) in enumerate(lobes):
        lobe(k,f"{name}-{i}",bone,ink,4,(x,y,z),(a,b,c),tuple(near[v]-.002+ranks[v].index(i)/1e5 for v in range(3)))
def bloom(k,id,bone,p,n,faces,r,on=None,white=True):
    """🌹️ A blossom at the point `p` on a lobe of the mass `on`, looking out along `n`: a black ball, at 1:50 with a white ball pushed out of it; it is painted over the mass in the views named in `faces` (e, f, p) and under it in the others."""
    auto=((r-p[2])/1000,(p[0]+r)/1000,(p[1]+r)/1000+k.lift[1])
    order=tuple((ORDER[on][i]+.003 if v in faces else ORDER[on][i]-.01) if on else auto[i] for i,v in enumerate("efp"))
    lobe(k,id+"-sepal" if white else id,bone,"K",5,p,(r,r,r),order)
    if white:
        lobe(k,id,bone,"W",5,tuple(p[i]+n[i]*r*.3 for i in range(3)),(r*.8,r*.8,r*.8),tuple(v+.001 for v in order))
def leaf(k,id,bone,ink,a,b,w,thin):
    """🍃️ One pointed leaf from its stalk `a` to its tip `b` (millimetres): a blade of half width `w`, 22 mm thick across the axis named in `thin`."""
    d=[b[i]-a[i] for i in range(3)]
    axis="xyz"[max(range(3),key=lambda i:abs(d[i]))]
    cross={"y":"xz","x":"yz","z":"xy"}[axis]
    member(k,id,bone,ink,4,axis,[(*(a[i]+d[i]*t for i in range(3)),*((11*max(s,.3) if c==thin else w*s) for c in cross)) for t,s in LEAF],exp=2)
def group(k,name,bone,base,plane,tips,w):
    """☘️ A small leaf group: pointed leaves fanning from `base` to the typed tips (offset along the plane, offset up), blades in the plane of `plane` (x: seen in the side elevation, z: seen from ahead); the last leaf is the black underside."""
    for j,(du,dy) in enumerate(tips):
        tip=(base[0]+du,base[1]+dy,base[2]) if plane=="x" else (base[0],base[1]+dy,base[2]+du)
        leaf(k,f"{name}-{j}",bone,"K" if j==len(tips)-1 else "W",base,tip,w,"z" if plane=="x" else "x")
def canes(k,chains,r,free=()):
    for name,points in chains:
        for j,(a,b) in enumerate(zip(points,points[1:]),1):
            line(k,f"{name}-{j}","rose-cane","K",6,(*a,r),(*b,0 if name in free and j==len(points)-1 else r),role="body")
def spikes(k,bone,teeth,r):
    """🗡️ The jagged edge of the black underside: black teeth hanging from under a mass, each from its root to its tip."""
    for i,(a,b) in enumerate(teeth,1):
        line(k,f"spray-tooth-{i}",bone,"K",4,(*a,r),(*b,0))
def rose_fine(k):
    drop=(28,40,28)
    mass(k,"spray-corner","rose-crown",(("W",1640,2700,-1120,300,205,300),("W",1400,2650,-1330,230,175,220),("W",1720,2650,-1440,240,180,215),("L",1902,2650,-1250,225,180,230),("L",1900,2650,-900,220,170,220),("W",1420,2660,-880,230,175,230),("W",1660,2790,-1250,170,115,170)),8,drop)
    mass(k,"spray-ahead","rose-crown",(("L",1890,2650,-560,230,170,210),("W",1700,2630,-470,190,145,200),("L",1900,2640,-200,210,155,200),("W",1720,2620,-120,170,130,180),("L",1890,2620,130,190,140,190),("W",1790,2600,330,150,115,150)),8,drop)
    mass(k,"spray-middle","rose-crown",(("W",1400,2650,-540,220,165,210),("L",1470,2630,-250,190,145,190),("W",1330,2610,-30,160,120,170),("W",1130,2630,-620,200,150,200),("W",940,2640,-800,210,160,220),("L",980,2620,-480,180,135,180),("W",920,2600,-250,150,115,150)),8,drop)
    mass(k,"spray-leader","rose-crown",(("W",1130,2640,-1240,210,160,210),("W",900,2630,-1330,190,145,180),("L",870,2620,-1100,180,135,180),("W",650,2610,-1230,170,125,170),("W",480,2600,-1150,130,100,130)),8,drop)
    spikes(k,"rose-crown",(((1500,2520,-1560),(1520,2360,-1575)),((1700,2510,-1590),(1725,2330,-1600)),((1900,2520,-1480),(1930,2370,-1490)),((2090,2520,-1150),(2100,2380,-1140)),((2080,2520,-800),(2095,2390,-790)),((2085,2500,-420),(2095,2380,-410)),((2070,2500,-40),(2080,2390,-30)),((1640,2500,-300),(1650,2370,-290)),((1170,2500,-500),(1180,2370,-490)),((1175,2500,-800),(1185,2380,-790)),((700,2500,-700),(705,2390,-690)),((900,2510,-1480),(915,2370,-1490)),((640,2500,-1380),(650,2390,-1385))),60)
    for i,(on,p,n,faces) in enumerate((("spray-corner",(1700,2823,-1351),(.2,.6,-.77),"ep"),("spray-corner",(1624,2742,-1588),(-.4,.6,-.69),"ep"),("spray-corner",(2060,2750,-1340),(.7,.6,-.39),"efp"),("spray-corner",(1380,2825,-840),(-.2,.95,.2),"p"),("spray-ahead",(2062,2740,-638),(.75,.55,-.37),"fp"),("spray-middle",(835,2765,-873),(-.5,.8,-.33),"p"),("spray-leader",(1130,2718,-1423),(0,.5,-.87),"ep"),("spray-leader",(616,2682,-1361),(-.2,.6,-.77),"ep"),("spray-ahead",(2023,2705,157),(.7,.7,.14),"fp"),("spray-middle",(1510,2765,-250),(.2,.95,0),"p")),1):
        bloom(k,f"bloom-{i}","rose-crown",p,n,faces,48,on)
    for name,points,planes in (("hang-1",((1170,2540,-900),(1186,2260,-916),(1174,2040,-904)),"xz"),("hang-2",((2015,2540,-1150),(2025,2300,-1165),(2018,2110,-1158)),"xz"),("hang-3",((1850,2540,-1555),(1872,2290,-1580),(1860,2090,-1572)),"xx")):
        line(k,f"{name}-1","rose-crown","K",6,(*points[0],9),(*points[1],8),role="body")
        line(k,f"{name}-2","rose-crown","K",6,(*points[1],8),(*points[2],0),role="body")
        group(k,f"spray-{name}-high","rose-crown",points[1],planes[0],((-115,-95),(-25,-170),(118,-80)),34)
        group(k,f"spray-{name}-low","rose-crown",points[2],planes[1],((-105,-70),(15,-165),(110,-105)),32)
    lobe(k,"rose-stool","rose-cane","K",6,(1790,52,-1190),(72,52,72),(1.262,1.862,.104))
    canes(k,(("cane-1",((1790,40,-1190),(1764,420,-1224),(1690,800,-1226),(1730,1200,-1224),(1774,1560,-1196),(1776,1960,-1150),(1768,2545,-1176))),("cane-2",((1796,40,-1184),(1775,520,-1146),(1777,1010,-1104),(1775,1500,-1160),(1740,2010,-1224),(1700,2545,-1222))),("cane-3",((1802,40,-1196),(1900,560,-1252),(1962,1040,-1330)))),12,free=("cane-3",))
    for i,(base,plane,tips) in enumerate((((1690,760,-1233),"x",((-120,60),(-35,150),(115,95))),((1773,1100,-1130),"z",((-115,-70),(20,-160),(120,-60))),((1730,1450,-1233),"x",((-125,-50),(-10,-165),(120,-85))),((1773,1790,-1180),"z",((-110,80),(15,165),(118,70))),((1680,2130,-1233),"x",((-118,75),(-20,160),(122,60))),((1773,2330,-1110),"z",((-112,-80),(10,-160),(115,-95)))),1):
        group(k,f"spray-cane-{i}","rose-cane",base,plane,tips,34)
    bloom(k,"bloom-11","rose-cane",(1752,1120,-1240),(0,0,-1),"efp",48)
    bloom(k,"bloom-12","rose-cane",(1790,2050,-1170),(1,0,0),"efp",48)
def rose_medium(k):
    drop=(40,55,40)
    mass(k,"spray-corner","rose-crown",(("W",1640,2700,-1130,310,205,310),("W",1560,2650,-1425,290,180,230),("L",1880,2650,-1180,235,180,260),("W",1390,2660,-950,240,175,250)),15,drop)
    mass(k,"spray-ahead","rose-crown",(("L",1890,2650,-540,225,170,250),("L",1890,2630,-100,220,155,230),("W",1790,2610,260,170,125,170)),15,drop)
    mass(k,"spray-middle","rose-crown",(("W",1400,2650,-480,240,170,260),("W",1000,2640,-720,250,165,260),("L",1180,2620,-250,200,140,200)),15,drop)
    mass(k,"spray-leader","rose-crown",(("W",1050,2640,-1270,240,165,230),("W",680,2620,-1200,200,140,190)),15,drop)
    spikes(k,"rose-crown",(((1560,2520,-1570),(1580,2330,-1580)),((1900,2520,-1420),(1925,2350,-1430)),((2085,2510,-700),(2095,2360,-690)),((1180,2500,-560),(1190,2350,-550)),((760,2500,-1380),(770,2370,-1385))),70)
    for i,(on,p,faces) in enumerate((("spray-corner",(1702,2823,-1369),"ep"),("spray-corner",(1473,2730,-1595),"ep"),("spray-corner",(2056,2728,-1276),"efp"),("spray-ahead",(2059,2717,-630),"fp"),("spray-middle",(1400,2780,-480),"p"),("spray-leader",(1050,2695,-1470),"ep")),1):
        bloom(k,f"bloom-{i}","rose-crown",p,(0,0,0),faces,35,on,white=False)
    for name,x,z,plane in (("hang-1",1170,-900,"x"),("hang-3",1855,-1560,"x")):
        line(k,name,"rose-crown","K",6,(x,2540,z,10),(x+14,2200,z-12,0),role="body")
        group(k,f"spray-{name}","rose-crown",(x+14,2200,z-12),plane,((-150,-110),(10,-230),(150,-120)),34)
    lobe(k,"rose-stool","rose-cane","K",6,(1790,50,-1190),(75,50,75),(1.265,1.865,.1))
    canes(k,(("cane-1",((1790,40,-1190),(1700,820,-1226),(1776,1600,-1196),(1768,2545,-1176))),("cane-2",((1796,40,-1184),(1777,1000,-1110),(1745,1900,-1224),(1700,2545,-1222)))),12)
    for i,(base,plane,tips) in enumerate((((1700,900,-1233),"x",((-160,90),(-30,220),(150,120))),((1773,1560,-1150),"z",((-150,-100),(20,-230),(155,-90))),((1690,2150,-1233),"x",((-155,-80),(-20,-225),(150,-120)))),1):
        group(k,f"spray-cane-{i}","rose-cane",base,plane,tips,34)
def rose_coarse(k):
    mass(k,"spray-crown","rose-crown",(("W",1640,2700,-1130,270,205,270),("W",1480,2660,-1420,230,180,235),("L",1870,2660,-1280,230,185,240),("L",1880,2650,-700,220,180,260),("L",1870,2630,-200,210,160,250),("W",1790,2610,230,170,130,170)),24,(55,75,55))
    mass(k,"spray-arm","rose-crown",(("W",1380,2660,-850,240,180,250),("W",1400,2640,-380,220,165,240),("W",1000,2640,-760,240,170,250),("L",1180,2620,-300,190,140,190),("W",1080,2640,-1280,230,165,220),("W",720,2620,-1180,200,145,190)),24,(55,75,55))
    mass(k,"spray-cane-low","rose-cane",(("W",1690,640,-1248,108,125,75),("W",1745,830,-1252,100,120,72),("L",1790,1030,-1180,75,125,102),("W",1700,1230,-1250,105,120,74)),24,(30,45,30))
    mass(k,"spray-cane-high","rose-cane",(("L",1792,1800,-1150,75,125,105),("W",1705,1990,-1250,108,125,74),("W",1750,2180,-1250,100,120,72)),24,(30,45,30))
    spikes(k,"rose-crown",(((1600,2520,-1560),(1625,2330,-1570)),((2070,2510,-800),(2085,2350,-790))),80)
    for i,(on,p,faces) in enumerate(((("spray-crown",(1702,2823,-1340),"ep"),("spray-crown",(2035,2740,-1280),"efp"),("spray-arm",(1000,2795,-760),"p"))),1):
        bloom(k,f"bloom-{i}","rose-crown",p,(0,0,0),faces,45,on,white=False)
    canes(k,(("cane",((1790,20,-1190),(1776,1250,-1232),(1770,2545,-1180))),),20)
def rose_sign(k):
    mass(k,"spray-crown","rose-crown",(("W",1640,2690,-1130,250,200,250),("W",1470,2670,-1410,220,180,220),("L",1840,2670,-1300,230,185,230),("L",1850,2660,-760,220,180,250),("L",1850,2640,-250,210,165,250),("W",1790,2620,200,190,150,190),("W",1380,2660,-800,240,180,250),("W",1380,2640,-330,220,165,230),("W",1000,2650,-780,240,175,250),("W",1060,2650,-1280,230,170,220),("W",720,2630,-1180,200,150,190)),50,(80,100,80))
    mass(k,"spray-cane","rose-cane",(("W",1700,850,-1258,110,150,80),("W",1765,1090,-1238,95,150,95),("W",1700,1330,-1258,110,150,80)),50,(40,70,40))
    spikes(k,"rose-crown",(((1620,2520,-1500),(1650,2300,-1510)),),110)
    member(k,"cane","rose-cane","K",6,"y",[(1800,0,-1215,75,75),(1790,2540,-1200,15,15)],exp=3)
def braces(k):
    for name,x,z,d in BRACES:
        member(k,f"brace-{name}",f"brace-{name}","K",0,"y",[(x+d*3,1743,z,56.6,40),(x+d*560,2300,z,56.6,40)])
def beams(k,ink,cut):
    for name,z in (("a",1150),("b",-1150)):
        member(k,f"beam-{name}",f"beam-{name}",ink,0,"x",[(-2000,2410,z,50,40),(-1900,2380,z,80,40),(1900,2380,z,80,40),(2000,2410,z,50,40)] if cut else [(-2000,2380,z,80,40),(2000,2380,z,80,40)])
def rafters(k,old,new,cut,places=RAFTERS):
    for i,x in enumerate(places,1):
        fresh=x==0
        member(k,"rafter-new" if fresh else f"rafter-{i}","rafter-new" if fresh else "rafters",new if fresh else old,1 if fresh else 0,"z",[(x,2515,-1500,30,35),(x,2490,-1420,30,60),(x,2490,1420,30,60),(x,2515,1500,30,35)] if cut else [(x,2490,-1500,30,60),(x,2490,1500,30,60)])
def fine(k):
    for n,x,z in POSTS:
        out=-1 if z<0 else 1
        member(k,f"pin-{n}",f"post-{n}","K",3,"y",[(x,0,z,24,24),(x,100,z,24,24)],exp=2)
        member(k,f"plate-{n}",f"post-{n}","K",3,"y",[(x,98,z,70,70),(x,108,z,70,70)])
        for side,s in (("out",out),("in",-out)):
            member(k,f"strap-{n}-{side}",f"post-{n}","K",3,"y",[(x,108,z+s*65,30,5),(x,308,z+s*65,30,5)])
        for j,y in enumerate((168,258),1):
            member(k,f"bolt-{n}-{j}",f"post-{n}","W",3,"z",[(x,y,z+out*70,10,10),(x,y,z+out*73,10,10)],exp=2,role="texture")
        foot=360 if n=="b1" else 108
        member(k,f"post-{n}",f"post-{n}","W",0,"y",[(x,foot,z,60,60),(x,2300,z,60,60)])
        member(k,f"post-shade-{n}",f"post-{n}","K",0,"y",[(x+52,foot+2,z,9,61),(x+52,2298,z,9,61)])
    member(k,"rot-b1","post-b1","K",2,"y",[(-1700,108,-1150,50,50),(-1700,210,-1150,41,43),(-1700,360,-1150,60,60)])
    for n,x,z,top in (("b2",0,-1211,350),("b3",1700,-1211,390),("a1",-1700,1211,370)):
        member(k,f"rust-{n}",f"post-{n}","L",3,"y",[(x,108,z,52,1.5),(x+6,top,z,40,1.5)],role="texture")
    braces(k)
    beams(k,"W",True)
    rafters(k,"L","W",True)
    line(k,"check-beam-1","beam-b","K",0,(-1500,2402,-1191,4),(-700,2388,-1191,0))
    line(k,"check-beam-2","beam-b","K",0,(950,2372,-1191,4),(250,2386,-1191,0))
    line(k,"check-post-b2","post-b2","K",0,(-12,1560,-1211,4),(4,900,-1211,0))
    line(k,"check-post-b1","post-b1","K",0,(-1712,1250,-1211,4),(-1692,640,-1211,0))
    line(k,"check-post-a2","post-a2","K",0,(-8,1900,1211,4),(10,1300,1211,0))
    rose_fine(k)
def medium(k):
    for n,x,z in POSTS:
        member(k,f"pin-{n}",f"post-{n}","K",3,"y",[(x,0,z,24,24),(x,96,z,24,24)],exp=2)
        member(k,f"plate-{n}",f"post-{n}","K",3,"y",[(x,96,z,70,70),(x,116,z,70,70)])
        foot=420 if n=="b1" else 116
        member(k,f"post-{n}",f"post-{n}","W",0,"y",[(x,foot,z,60,60),(x,2300,z,60,60)])
        member(k,f"post-shade-{n}",f"post-{n}","K",0,"y",[(x+51,foot+2,z,11,61),(x+51,2298,z,11,61)])
    member(k,"rot-b1","post-b1","K",2,"y",[(-1700,116,-1150,52,52),(-1700,250,-1150,40,42),(-1700,420,-1150,60,60)])
    braces(k)
    beams(k,"W",True)
    rafters(k,"L","W",True)
    line(k,"check-beam","beam-b","K",0,(-1500,2400,-1191,10),(-500,2385,-1191,0))
    rose_medium(k)
def coarse(k):
    for n,x,z in POSTS:
        member(k,f"pin-{n}",f"post-{n}","K",3,"y",[(x,0,z,24,24),(x,110,z,24,24)],exp=2)
        foot=400 if n=="b1" else 110
        member(k,f"post-{n}",f"post-{n}","W",0,"y",[(x,foot,z,60,60),(x,2300,z,60,60)])
    member(k,"rot-b1","post-b1","K",2,"y",[(-1700,110,-1150,60,60),(-1700,400,-1150,60,60)])
    braces(k)
    beams(k,"W",False)
    rafters(k,"K","W",False)
    rose_coarse(k)
def sign(k):
    for n,x,z in POSTS:
        member(k,f"post-{n}",f"post-{n}","K",0,"y",[(x,0,z,60,60),(x,2300,z,60,60)])
    braces(k)
    beams(k,"K",False)
    rafters(k,"K","K",False,RAFTERS[::2])
    rose_sign(k)
def figure(k,s):
    {"50":fine,"100":medium,"200":coarse,"500":sign}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)

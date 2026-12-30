"""🔌️ A slender stainless charging pillar stands on its buried footing: one tall service door and four lockers as white leaves on a black front, a hazed display head under a monopitch cap, one dark galvanised door with a padlock."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-ebike-charging-pillar"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-23"
M=["stainless","steel-galv","polycarbonate","polymer","concrete"]
NOTES=text("A slender stainless charging pillar on its buried footing: white door leaves on a black front, a hazed display head under a monopitch cap, one dark galvanised door with a padlock.","Eine schlanke Edelstahl-Ladesäule auf ihrem Fundament: weiße Türblätter auf schwarzer Front, ein trüber Displaykopf unter der Pultdachhaube, eine dunkle verzinkte Tür mit Vorhängeschloss.")
DECISIONS=bilingual_decisions([["White casing with a black front and a toned far side, five white leaves with black hinges and lock plates, the galvanised door in dark tone with hasp and padlock, toned pane with three faded rows, cap with a black soffit, marker tag, tyre smear, sticker ghost, handlebar and pedal strokes, dirt runs, sockets and board behind the doors.","Weißes Gehäuse mit schwarzer Front und getönter Rückseite, fünf weiße Blätter mit schwarzen Bändern und Schlossplatten, die verzinkte Tür im dunklen Ton mit Überfalle und Vorhängeschloss, getönte Scheibe mit drei verblassten Zeilen, Haube mit schwarzer Untersicht, Filzstift-Tag, Reifenspur, Aufkleberrest, Lenker- und Pedalstriche, Schmutzläufer, Steckdosen und Verteiler hinter den Türen."],["Casing, black front, toned far side, five leaves with lock plates, the dark door with one padlock block, toned pane, one stroke per trace.","Gehäuse, schwarze Front, getönte Rückseite, fünf Blätter mit Schlossplatten, die dunkle Tür mit einem Schlossblock, getönte Scheibe, ein Strich je Spur."],["White pillar with a black front and far side, five leaves parted by widened black gaps, the galvanised door as the one tone, white cap.","Weiße Säule mit schwarzer Front und Rückseite, fünf Blätter mit verbreiterten schwarzen Fugen, die verzinkte Tür als einziger Ton, weiße Haube."],["A sign: white shaft on the white footing under a black head and cap.","Ein Zeichen: weißer Schaft auf weißem Fundament unter schwarzem Kopf und schwarzer Haube."]],["True 360 by 260 mm casing, 1.52 m to the cap, doors at their true heights; the cap rises 45 mm to the front instead of 30 mm.","Wahres Gehäuse von 360 auf 260 mm, 1,52 m bis zur Haube, Türen in wahrer Höhe; die Haube steigt nach vorn um 45 statt 30 mm."],["Anchor rods, locker floors, key wear, folds of the sheet.","Ankerstangen, Fachböden, Schlüsselspuren, Blechkanten."])
VOLUME_DECISIONS=DECISIONS
PLATES="""
50 base-plate pillar K y/12 0 0,0,0,130,215 0,10,0,130,215
50 nut-fr pillar K y/2 1 85,10,-197,10,10 85,24,-197,10,10
50 nut-fl pillar K y/2 1 85,10,197,10,10 85,24,197,10,10
50 nut-rr pillar K y/2 1 -85,10,-197,10,10 -85,24,-197,10,10
50 nut-rl pillar K y/2 1 -85,10,197,10,10 -85,24,197,10,10
50 casing pillar W y/12 0 0,10,0,130,180 0,1520,0,130,180
50 front pillar K y/12 0 115,10,0,15,181 115,1520,0,15,181
50 far-side pillar D y/12 0 0,10,181.5,100,1.5 0,1520,181.5,100,1.5
50 seam pillar K y/12 0 0,1295,0,131,181 0,1305,0,131,181
50 cap pillar W x/12 0 -145,1530,0,10,195 165,1552.5,0,32.5,195
50 cap-far pillar K x/12 0 -145,1530,196,10,1 165,1552.5,196,32.5,1
50 soffit pillar K y/12 0 10,1514,0,155,195 10,1520,0,155,195
50 pane pillar L y/12 2 131.5,1365,-20,1.5,70 131.5,1465,-20,1.5,70
50 row-1 pillar K z/12 2 134,1441,-76,1,6 134,1441,26,1,6
50 row-2 pillar K z/12 2 134,1415,-76,1,6 134,1415,-18,1,6
50 row-3 pillar K z/12 2 134,1389,-76,1,6 134,1389,4,1,6
50 board pillar W y/12 3 131,70,0,1,110 131,290,0,1,110
50 breakers pillar K z/12 3 133,205,-72,1,13 133,205,72,1,13
50 socket-1 pillar W y/12 3 131,420,0,1,40 131,500,0,1,40
50 socket-2 pillar W y/12 3 131,660,0,1,40 131,740,0,1,40
50 socket-3 pillar W y/12 3 131,900,0,1,40 131,980,0,1,40
50 socket-4 pillar W y/12 3 131,1140,0,1,40 131,1220,0,1,40
50 service-leaf service-door W y/12 0 139,25,-2,9,166 139,335,-2,9,166
50 service-hinge service-door K y/2 0 139,35,170,6,6 139,325,170,6,6
50 service-lock service-door K x/12 0 148,180,-140,13,13 156,180,-140,13,13
50 leaf-1 locker-door-1 W y/12 0 139,345,-2,9,166 139,575,-2,9,166
50 hinge-1 locker-door-1 K y/2 0 139,355,170,6,6 139,565,170,6,6
50 lock-1 locker-door-1 K x/12 0 148,460,-140,13,13 156,460,-140,13,13
50 leaf-2 locker-door-2 W y/12 0 139,585,-2,9,166 139,815,-2,9,166
50 hinge-2 locker-door-2 K y/2 0 139,595,170,6,6 139,805,170,6,6
50 lock-2 locker-door-2 K x/12 0 148,700,-140,13,13 156,700,-140,13,13
50 leaf-3 locker-door-3 D y/12 1 139,825,-2,9,166 139,1055,-2,9,166
50 hinge-3 locker-door-3 K y/2 1 139,835,170,6,6 139,1045,170,6,6
50 hasp-3 locker-door-3 K x/12 1 148,952,-130,10,36 154,952,-130,10,36
50 padlock-3 locker-door-3 K x/12 1 148,912,-142,24,17 162,912,-142,24,17
50 leaf-4 locker-door-4 W y/12 0 139,1065,-2,9,166 139,1295,-2,9,166
50 hinge-4 locker-door-4 K y/2 0 139,1075,170,6,6 139,1285,170,6,6
50 lock-4 locker-door-4 K x/12 0 148,1180,-140,13,13 156,1180,-140,13,13
50 sticker-4 locker-door-4 L z/12 0 149,1245,28,1,26 149,1245,112,1,26
100 casing pillar W y/12 0 0,0,0,130,180 0,1520,0,130,180
100 front pillar K y/12 0 117,0,0,13,182 117,1520,0,13,182
100 far-side pillar D y/12 0 0,0,182.5,100,2.5 0,1520,182.5,100,2.5
100 cap pillar W x/12 0 -145,1530,0,10,195 165,1552.5,0,32.5,195
100 cap-far pillar K x/12 0 -145,1530,197,10,2 165,1552.5,197,32.5,2
100 pane pillar L y/12 2 132.5,1360,-20,2.5,75 132.5,1470,-20,2.5,75
100 board pillar W y/12 3 131.5,70,0,1.5,110 131.5,290,0,1.5,110
100 socket-1 pillar W y/12 3 131.5,420,0,1.5,40 131.5,500,0,1.5,40
100 socket-2 pillar W y/12 3 131.5,660,0,1.5,40 131.5,740,0,1.5,40
100 socket-3 pillar W y/12 3 131.5,900,0,1.5,40 131.5,980,0,1.5,40
100 socket-4 pillar W y/12 3 131.5,1140,0,1.5,40 131.5,1220,0,1.5,40
100 service-leaf service-door W y/12 0 139,25,-2,9,166 139,335,-2,9,166
100 service-lock service-door K x/12 0 148,180,-138,15,15 156,180,-138,15,15
100 leaf-1 locker-door-1 W y/12 0 139,345,-2,9,166 139,575,-2,9,166
100 lock-1 locker-door-1 K x/12 0 148,460,-138,15,15 156,460,-138,15,15
100 leaf-2 locker-door-2 W y/12 0 139,585,-2,9,166 139,815,-2,9,166
100 lock-2 locker-door-2 K x/12 0 148,700,-138,15,15 156,700,-138,15,15
100 leaf-3 locker-door-3 D y/12 1 139,825,-2,9,166 139,1055,-2,9,166
100 padlock-3 locker-door-3 K x/12 1 148,935,-134,38,26 162,935,-134,38,26
100 leaf-4 locker-door-4 W y/12 0 139,1065,-2,9,166 139,1295,-2,9,166
100 lock-4 locker-door-4 K x/12 0 148,1180,-138,15,15 156,1180,-138,15,15
200 casing pillar W y/12 0 0,0,0,130,180 0,1520,0,130,180
200 front pillar K y/12 0 120,0,0,10,180 120,1520,0,10,180
200 far-side pillar K y/12 0 0,0,184,130,4 0,1520,184,130,4
200 cap pillar W x/12 0 -145,1535,0,15,195 165,1550,0,30,195
200 service-leaf service-door W y/12 0 145,30,-2,15,166 145,310,-2,15,166
200 leaf-1 locker-door-1 W y/12 0 145,350,-2,15,166 145,550,-2,15,166
200 leaf-2 locker-door-2 W y/12 0 145,590,-2,15,166 145,790,-2,15,166
200 leaf-3 locker-door-3 D y/12 1 145,830,-2,15,166 145,1030,-2,15,166
200 leaf-4 locker-door-4 W y/12 0 145,1070,-2,15,166 145,1270,-2,15,166
"""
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
def slab(k,id,bone,ink,material,x0,x1,y0,y1,z0,z1):
    """🧱️ A razor-edged block between six planes in millimetres: a box in the body, a rectangle in each view."""
    a,b,c,d,e,f=(v/1000 for v in (x0,x1,y0,y1,z0,z1))
    k.box(id,bone,SWATCH[ink],((a+b)/2,(c+d)/2,(e+f)/2),(b-a,d-c,f-e),material=material)
    k.el(id,bone,P([(a,c),(b,c),(b,d),(a,d)]),SWATCH[ink],z=-e)
    k.fr(id,bone,P([(e,c),(f,c),(f,d),(e,d)]),SWATCH[ink],z=b)
    k.pl(id,bone,P([(a,e),(b,e),(b,f),(a,f)]),SWATCH[ink],z=d)
def figure(k,s):
    if s=="50":
        slab(k,"footing","footing","W",M[4],-250,246,-600,0,-300,296)
        slab(k,"footing-front","footing","L",M[4],246,250,-600,0,-300,296)
        slab(k,"footing-far","footing","L",M[4],-250,250,-600,0,296,300)
    if s=="100":
        slab(k,"footing","footing","W",M[4],-250,244,-600,0,-300,294)
        slab(k,"footing-front","footing","L",M[4],244,250,-600,0,-300,294)
        slab(k,"footing-far","footing","L",M[4],-250,250,-600,0,294,300)
    if s=="200":
        slab(k,"footing","footing","W",M[4],-250,250,-600,0,-300,290)
        slab(k,"footing-far","footing","K",M[4],-250,250,-600,0,290,300)
    if s=="500":
        slab(k,"footing","footing","W",M[4],-250,250,-600,0,-300,300)
        slab(k,"shaft","pillar","W",M[0],-130,160,0,1300,-180,180)
        slab(k,"head","pillar","K",M[0],-130,160,1300,1490,-180,180)
        slab(k,"cap","pillar","K",M[0],-145,165,1490,1560,-195,195)
    plates(k,s,M,PLATES)
    if s=="50":
        stroke(k,"tag-a","service-door","K",M[0],"149,282,-92,9 149,196,-32,0")
        stroke(k,"tag-b","service-door","K",M[0],"149,290,-38,9 149,204,22,0")
        stroke(k,"tag-c","service-door","K",M[0],"149,222,-112,8 149,246,70,0")
        stroke(k,"tyre-smear","service-door","D",M[0],"149,88,30,18 149,104,-128,0")
        stroke(k,"handlebar-a","pillar","K",M[0],"-66,1012,-181,6 74,988,-181,0")
        stroke(k,"handlebar-b","pillar","K",M[0],"-24,972,-181,5 62,1002,-181,0")
        stroke(k,"pedal-a","pillar","K",M[0],"-62,304,-181,5 -100,250,-181,0")
        stroke(k,"pedal-b","pillar","K",M[0],"-30,300,-181,5 -68,246,-181,0")
        stroke(k,"pedal-c","pillar","K",M[0],"2,290,-181,4 -30,244,-181,0")
        stroke(k,"dirt-a","pillar","K",M[0],"-72,1512,-181,6 -72,1392,-181,0")
        stroke(k,"dirt-b","pillar","K",M[0],"24,1512,-181,5 24,1436,-181,0")
    if s=="100":
        stroke(k,"tag","service-door","K",M[0],"149,286,-84,11 149,186,-12,0")
        stroke(k,"tyre-smear","service-door","D",M[0],"149,92,36,35 149,104,-128,0")
        stroke(k,"handlebar","pillar","K",M[0],"-66,1012,-181,10 74,988,-181,0")
        stroke(k,"dirt","pillar","K",M[0],"-72,1510,-181,10 -72,1380,-181,0")
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)

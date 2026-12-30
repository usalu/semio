"""🍂 A municipal leaf cart stands on two fat black tyres and two thin rear legs: an open see-through cage of black mesh with a toned leaf heap inside, its right mesh field creased and torn off the top rail, one toned and one white rim, and a leaf rake standing high above the right rear corner."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-leaf-collection-cart"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["steel-galvanised","mesh-galvanised","plywood-film-faced","rubber","steel-red-paint","leaf-litter","ash-wood","spring-steel"]
NOTES=text("A municipal leaf cart stands on two fat black tyres and two thin rear legs: an open see-through cage of black mesh with a toned leaf heap inside, its right mesh field creased and torn off the top rail, one toned and one white rim, and a leaf rake standing high above the right rear corner.","Ein kommunaler Laubwagen steht auf zwei dicken schwarzen Reifen und zwei dünnen hinteren Stützen: ein offener, durchsichtiger Korb aus schwarzem Gitter mit einem getönten Laubhaufen darin, das rechte Gitterfeld geknickt und vom Obergurt abgerissen, eine getönte und eine weiße Felge, und ein Laubbesen hoch über der rechten hinteren Ecke.")
DECISIONS=bilingual_decisions([["White tube frame with key lines, black mesh wires you look through, black gate frame with the wire patch and its crossed ties; the right mesh field creased, sagging and torn off the top rail; one toned heap of eight lumps with one common outline, black and white leaves; toned right rim with chips, white left rim; black grips with a tear, rust runs, mud on the tyre, split white rake handle and a fan of nine black tines.","Weißer Rohrrahmen mit Konturlinien, schwarze Gitterdrähte zum Hindurchsehen, schwarzer Klappenrahmen mit dem Drahtflicken und seinen gekreuzten Bindungen; das rechte Gitterfeld geknickt, durchhängend und vom Obergurt abgerissen; ein getönter Haufen aus acht Buckeln mit einer gemeinsamen Kontur, schwarze und weiße Blätter; getönte rechte Felge mit Abplatzern, weiße linke Felge; schwarze Griffe mit Riss, Rostläufer, Schlamm am Reifen, gespaltener weißer Besenstiel und ein Fächer aus neun schwarzen Zinken."],["Black tube frame at true width, a wide mesh of black wires with the crease and the torn top, the patch as a white square with a black cross, a toned heap of four lumps with two groups of leaves, one toned and one white rim with black hubs, rake with seven tines.","Schwarzer Rohrrahmen in wahrer Breite, ein weites Gitter aus schwarzen Drähten mit dem Knick und dem Abriss oben, der Flicken als weißes Quadrat mit schwarzem Kreuz, ein getönter Haufen aus vier Buckeln mit zwei Blattgruppen, eine getönte und eine weiße Felge mit schwarzen Naben, Besen mit sieben Zinken."],["Black frame strokes with two by two wires per side round a toned heap of three lumps with one pair of black leaves; black tyres with one toned and one white rim; rake with five tines.","Schwarze Rahmenstriche mit zwei mal zwei Drähten je Seite um einen getönten Haufen aus drei Buckeln mit einem Paar schwarzer Blätter; schwarze Reifen mit einer getönten und einer weißen Felge; Besen mit fünf Zinken."],["A sign: an open box of black strokes on a white deck with one toned heap in it, two black discs with white rims, the handle bow and the rake as a black fan on a stroke.","Ein Zeichen: ein offener Kasten aus schwarzen Strichen auf einem weißen Boden mit einem getönten Haufen darin, zwei schwarze Scheiben mit weißen Felgen, der Griffbügel und der Besen als schwarzer Fächer auf einem Strich."]],["True length 1.36 m, width 0.98 m and height 1.77 m; the frame tubes keep their 30 mm, the push bar is 30 instead of 27 mm; the mesh wires are 8, 14 and 20 mm wide on a pitch widened to 125, 170 and 235 mm (the uprights at 1:200 to 370 mm); the torn gap is widened from 10 to 40 mm.","Wahre Länge 1,36 m, Breite 0,98 m und Höhe 1,77 m; die Rahmenrohre behalten ihre 30 mm, der Schiebebügel hat 30 statt 27 mm; die Gitterdrähte sind 8, 14 und 20 mm breit bei auf 125, 170 und 235 mm geweitetem Raster (die senkrechten bei 1:200 auf 370 mm); der Abriss ist von 10 auf 40 mm geweitet."],["Mesh wires between the drawn ones, tread and tyre shoulders, the dish of the rims, clip prongs of the rack; from 1:100 also grips, drop bolt, rust, mud and rim holes, from 1:200 the dent and the patch, at 1:500 the whole mesh.","Gitterdrähte zwischen den gezeichneten, Reifenprofil und Reifenschultern, die Schüssel der Felgen, die Zinken der Besenklemme; ab 1:100 auch Griffe, Fallriegel, Rost, Schlamm und Felgenlöcher, ab 1:200 Delle und Flicken, bei 1:500 das ganze Gitter."])
VOLUME_DECISIONS=DECISIONS
BARS="""
50 post-rear-r chassis W 0 -650,-620 20,1000 -350,-320
50 post-rear-l chassis W 0 -650,-620 20,1000 320,350
50 post-front-r chassis W 0 470,500 260,1000 -350,-320
50 post-front-l chassis W 0 470,500 260,1000 320,350
50 rail-bottom-r chassis W 0 -620,470 260,290 -350,-320
50 rail-bottom-l chassis W 0 -620,470 260,290 320,350
50 rail-top-r chassis W 0 -620,470 970,1000 -350,-320
50 rail-top-l chassis W 0 -620,470 970,1000 320,350
50 cross-bottom-rear chassis W 0 -650,-620 260,290 -320,320
50 cross-bottom-mid-a chassis K 0 -270,-240 260,290 -320,320
50 cross-bottom-mid-b chassis K 0 100,130 260,290 -320,320
50 cross-bottom-front chassis W 0 470,500 260,290 -320,320
50 cross-top-rear chassis W 0 -650,-620 970,1000 -320,320
50 cross-top-front chassis W 0 470,500 970,1000 -320,320
50 foot-r chassis K 3 -655,-615 0,22 -355,-315
50 foot-l chassis K 3 -655,-615 0,22 315,355
50 bracket-r chassis K 0 -30,30 180,260 -341,-329
50 bracket-l chassis K 0 -30,30 180,260 329,341
50 bolt gate K 0 495,509 292,376 -14,14
50 hinge-r gate K 0 475,501 948,972 -224,-176
50 hinge-l gate K 0 475,501 948,972 176,224
50 rack-cup chassis K 0 -659,-611 162,236 -424,-376
50 rack-lug chassis K 0 -650,-620 182,218 -376,-350
50 rack-clip chassis K 0 -658,-612 898,918 -420,-350
50/100/200 deck chassis W 2 -620,470 290,302 -320,320
50/100/200 gate-stile-r gate K 0 475,495 305,955 -310,-290
50/100/200 gate-stile-l gate K 0 475,495 305,955 290,310
50/100/200 gate-top gate K 0 475,495 935,955 -290,290
50/100/200 gate-bottom gate K 0 475,495 305,325 -290,290
100/200 post-rear-r chassis K 0 -650,-620 0,1000 -350,-320
100/200 post-rear-l chassis K 0 -650,-620 0,1000 320,350
100/200 post-front-r chassis K 0 470,500 260,1000 -350,-320
100/200 post-front-l chassis K 0 470,500 260,1000 320,350
100/200 rail-bottom-r chassis K 0 -620,470 260,290 -350,-320
100/200 rail-bottom-l chassis K 0 -620,470 260,290 320,350
100/200 rail-top-r chassis K 0 -620,470 970,1000 -350,-320
100/200 rail-top-l chassis K 0 -620,470 970,1000 320,350
100/200 cross-bottom-rear chassis K 0 -650,-620 260,290 -320,320
100 cross-bottom-mid chassis K 0 -85,-55 260,290 -320,320
100/200 cross-bottom-front chassis K 0 470,500 260,290 -320,320
100/200 cross-top-rear chassis K 0 -650,-620 970,1000 -320,320
100/200 cross-top-front chassis K 0 470,500 970,1000 -320,320
100/200 bracket-r chassis K 0 -30,30 180,260 -345,-325
100/200 bracket-l chassis K 0 -30,30 180,260 325,345
100 rack-cup chassis K 0 -659,-611 162,236 -424,-350
100 rack-clip chassis K 0 -655,-615 896,920 -414,-350
200 rack-cup chassis K 0 -660,-610 160,240 -425,-350
500 deck chassis W 2 -620,470 290,302 -320,320
500 rail-bottom-r chassis K 0 -650,500 260,290 -350,-320
500 rail-bottom-l chassis K 0 -650,500 260,290 320,350
500 cross-bottom-rear chassis K 0 -650,-620 260,290 -320,320
500 cross-bottom-front chassis K 0 470,500 260,290 -320,320
500 post-rear-r chassis K 0 -650,-620 0,1000 -350,-320
500 post-rear-l chassis K 0 -650,-620 0,1000 320,350
500 post-front-r chassis K 0 470,500 260,1000 -350,-320
500 post-front-l chassis K 0 470,500 260,1000 320,350
500 rail-top-r chassis K 0 -620,470 970,1000 -350,-320
500 rail-top-l chassis K 0 -620,470 970,1000 320,350
500 cross-top-rear chassis K 0 -650,-620 970,1000 -320,320
500 cross-top-front chassis K 0 470,500 970,1000 -320,320
500 gate-stile-r gate K 0 475,495 315,965 -310,-280
500 gate-stile-l gate K 0 475,495 315,965 280,310
500 gate-bottom gate K 0 475,495 315,345 -280,280
"""
TUBES="""
all axle-rod axle K 0 12.5 0,200,-477 0,200,477
50 handle-arm-r chassis W 0 15 -634,985,-335 -768,1017,-335
50 handle-arm-l chassis W 0 15 -634,985,335 -768,1017,335
50 handle-bar chassis W 0 15 -780,1020,-360 -780,1020,360
50 grip-r chassis K 3 19 -780,1020,-300 -780,1020,-50
50 grip-l chassis K 3 19 -780,1020,70 -780,1020,300
100/200/500 handle-arm-r chassis K 0 15 -634,985,-335 -780,1020,-335
100/200/500 handle-arm-l chassis K 0 15 -634,985,335 -780,1020,335
100/200/500 handle-bar chassis K 0 15 -780,1020,-350 -780,1020,350
50 rake-handle rake W 6 14 -635,172,-400 -635,1390,-400
100/200/500 rake-handle rake K 6 14 -635,172,-400 -635,1440,-400
50 rake-ferrule rake K 7 17 -635,1370,-400 -635,1470,-400
100 rake-ferrule rake K 7 20 -635,1380,-400 -635,1470,-400
"""
WIRES={"50":(4,"""
v-0 chassis -495,290,-335 -495,970,-335
v-1 chassis -370,290,-335 -370,970,-335
dent-v-0 chassis -224,290,-317 -232,930,-313
dent-v-1 chassis -50,290,-313 -44,934,-309
v-2 chassis 100,290,-335 100,970,-335
v-3 chassis 225,290,-335 225,970,-335
v-4 chassis 350,290,-335 350,970,-335
h-a0 chassis -620,400,-335 -290,400,-335
h-b0 chassis -290,400,-335 -140,391,-290
h-c0 chassis -140,391,-290 20,400,-335
h-d0 chassis 20,400,-335 470,400,-335
h-a1 chassis -620,525,-335 -290,525,-335
h-b1 chassis -290,525,-335 -140,511,-290
h-c1 chassis -140,511,-290 20,525,-335
h-d1 chassis 20,525,-335 470,525,-335
h-a2 chassis -620,650,-335 -290,650,-335
h-b2 chassis -290,650,-335 -140,629,-289
h-c2 chassis -140,629,-289 20,650,-335
h-d2 chassis 20,650,-335 470,650,-335
h-a3 chassis -620,775,-335 -290,775,-335
h-b3 chassis -290,775,-335 -140,745,-287
h-c3 chassis -140,745,-287 20,775,-335
h-d3 chassis 20,775,-335 470,775,-335
h-a4 chassis -620,895,-335 -290,895,-335
h-b4 chassis -290,895,-335 -140,852,-285
h-c4 chassis -140,852,-285 20,895,-335
h-d4 chassis 20,895,-335 470,895,-335
torn-b chassis -290,966,-335 -140,914,-284
torn-c chassis -140,914,-284 20,966,-335
far-v-0 chassis -495,290,335 -495,970,335
far-v-1 chassis -370,290,335 -370,970,335
far-v-2 chassis -245,290,335 -245,970,335
far-v-3 chassis -130,290,335 -130,970,335
far-v-4 chassis -20,290,335 -20,970,335
far-v-5 chassis 100,290,335 100,970,335
far-v-6 chassis 225,290,335 225,970,335
far-v-7 chassis 350,290,335 350,970,335
far-h-0 chassis -620,400,335 470,400,335
far-h-1 chassis -620,525,335 470,525,335
far-h-2 chassis -620,650,335 470,650,335
far-h-3 chassis -620,775,335 470,775,335
far-h-4 chassis -620,895,335 470,895,335
rear-v-0 chassis -635,290,-190 -635,970,-190
rear-v-1 chassis -635,290,-65 -635,970,-65
rear-v-2 chassis -635,290,65 -635,970,65
rear-v-3 chassis -635,290,190 -635,970,190
rear-h-0 chassis -635,400,-320 -635,400,320
rear-h-1 chassis -635,525,-320 -635,525,320
rear-h-2 chassis -635,650,-320 -635,650,320
rear-h-3 chassis -635,775,-320 -635,775,320
rear-h-4 chassis -635,895,-320 -635,895,320
gate-v-0 gate 485,325,-190 485,935,-190
gate-v-1 gate 485,325,-65 485,935,-65
gate-v-2 gate 485,325,65 485,935,65
gate-v-3 gate 485,325,190 485,935,190
gate-h-0 gate 485,400,-290 485,400,290
gate-h-1 gate 485,525,-290 485,525,290
gate-h-2 gate 485,650,-290 485,650,290
gate-h-3 gate 485,775,-290 485,775,290
gate-h-4 gate 485,895,-290 485,895,290
"""),"100":(7,"""
v-0 chassis -460,290,-335 -460,970,-335
v-1 chassis -290,290,-335 -290,970,-335
v-2 chassis 20,290,-335 20,970,-335
v-3 chassis 170,290,-335 170,970,-335
v-4 chassis 320,290,-335 320,970,-335
h-a0 chassis -620,460,-335 -290,460,-335
h-b0 chassis -290,460,-335 -140,446,-290
h-c0 chassis -140,446,-290 20,460,-335
h-d0 chassis 20,460,-335 470,460,-335
h-a1 chassis -620,630,-335 -290,630,-335
h-b1 chassis -290,630,-335 -140,608,-289
h-c1 chassis -140,608,-289 20,630,-335
h-d1 chassis 20,630,-335 470,630,-335
h-a2 chassis -620,800,-335 -290,800,-335
h-b2 chassis -290,800,-335 -140,768,-287
h-c2 chassis -140,768,-287 20,800,-335
h-d2 chassis 20,800,-335 470,800,-335
torn-b chassis -290,960,-335 -140,908,-284
torn-c chassis -140,908,-284 20,960,-335
far-v-0 chassis -460,290,335 -460,970,335
far-v-1 chassis -290,290,335 -290,970,335
far-v-2 chassis -135,290,335 -135,970,335
far-v-3 chassis 20,290,335 20,970,335
far-v-4 chassis 170,290,335 170,970,335
far-v-5 chassis 320,290,335 320,970,335
far-h-0 chassis -620,460,335 470,460,335
far-h-1 chassis -620,630,335 470,630,335
far-h-2 chassis -620,800,335 470,800,335
rear-v-0 chassis -635,290,-150 -635,970,-150
rear-v-1 chassis -635,290,0 -635,970,0
rear-v-2 chassis -635,290,150 -635,970,150
rear-h-0 chassis -635,460,-320 -635,460,320
rear-h-1 chassis -635,630,-320 -635,630,320
rear-h-2 chassis -635,800,-320 -635,800,320
gate-v-0 gate 485,325,-150 485,935,-150
gate-v-1 gate 485,325,0 485,935,0
gate-v-2 gate 485,325,150 485,935,150
gate-h-0 gate 485,460,-290 485,460,290
gate-h-1 gate 485,630,-290 485,630,290
gate-h-2 gate 485,800,-290 485,800,290
"""),"200":(10,"""
v-0 chassis -260,290,-335 -260,970,-335
v-1 chassis 110,290,-335 110,970,-335
h-0 chassis -620,510,-335 470,510,-335
h-1 chassis -620,745,-335 470,745,-335
far-v-0 chassis -260,290,335 -260,970,335
far-v-1 chassis 110,290,335 110,970,335
far-h-0 chassis -620,510,335 470,510,335
far-h-1 chassis -620,745,335 470,745,335
rear-v chassis -635,290,0 -635,970,0
rear-h-0 chassis -635,510,-320 -635,510,320
rear-h-1 chassis -635,745,-320 -635,745,320
gate-v gate 485,325,0 485,935,0
gate-h-0 gate 485,510,-290 485,510,290
gate-h-1 gate 485,745,-290 485,745,290
""")}
TINES={"50":(6,4,((-653,1464,-826,1703),(-649,1467,-783,1730),(-644,1469,-735,1749),(-640,1470,-686,1761),(-635,1470,-635,1766),(-630,1470,-584,1761),(-626,1469,-535,1749),(-621,1467,-487,1730),(-617,1464,-444,1703),(-724,1573,-682,1593),(-682,1593,-635,1600),(-635,1600,-588,1593),(-588,1593,-546,1573))),
"100":(8,8,((-653,1464,-822,1699),(-647,1468,-764,1736),(-641,1470,-701,1756),(-635,1470,-635,1762),(-629,1470,-569,1756),(-623,1468,-506,1736),(-617,1464,-448,1699),(-725,1572,-635,1600),(-635,1600,-545,1572))),
"200":(10,12,((-653,1464,-819,1696),(-645,1468,-734,1743),(-635,1470,-635,1758),(-625,1468,-536,1743),(-617,1464,-451,1696)))}
HEAP={"50":(("rear",-310,10,270,275,345),("mid",-40,-30,250,255,385),("front",200,25,245,265,295),("lump-a",-440,150,145,145,235),("lump-b",325,-150,130,140,205),("lump-c",-445,-150,140,140,215),("lump-d",60,190,150,112,215),("lump-e",335,165,120,130,175)),
"100":(("rear",-320,5,270,285,340),("mid",-40,-20,255,270,385),("front",210,15,245,280,285),("lump-a",-450,-120,140,165,225)),
"200":(("rear",-320,0,275,295,335),("mid",-30,0,265,290,385),("front",215,0,245,285,270)),
"500":(("rear",-210,0,385,300,385),("front",175,0,235,280,270))}
PEN={"50":10,"100":18,"200":30,"500":60}
LEAVES={"50":(("a0","K",-352,520,-210,44,-14,13,"e"),("a1","K",-300,548,-199,30,26,12,"e"),("a2","W",-318,492,-228,40,10,12,"e"),("b0","K",-10,618,-179,44,16,13,"e"),("b1","K",38,592,-191,34,-22,12,"e"),("b2","W",-30,574,-225,42,-8,12,"e"),("c0","K",236,470,-198,44,-12,13,"e"),("c1","K",286,498,-163,28,22,12,"e"),("c2","W",244,436,-221,38,14,12,"e"),("d0","K",-470,408,-275,40,18,12,"e"),("d1","K",352,384,-283,38,-20,12,"e"),("e0","K",-330,644,60,44,0,13,"p"),("e1","K",-282,632,96,36,0,12,"p"),("e2","W",-352,627,106,40,0,12,"p"),("f0","K",20,674,-70,44,0,13,"p"),("f1","W",-24,686,-28,38,0,12,"p"),("g0","K",210,598,70,42,0,13,"p"),("g1","K",262,588,20,34,0,12,"p"),("h0","K",-60,692,0,40,16,11,"pef"),("h1","K",180,596,40,38,20,11,"pef"),("i0","K",404,452,-90,14,0,16,"f"),("i1","K",434,420,60,14,0,16,"f"),("i2","W",415,440,96,14,0,15,"f")),
"100":(("a0","K",-330,540,-214,58,-20,20,"e"),("a1","K",-262,560,-190,42,34,18,"e"),("b0","K",190,480,-213,58,20,20,"e"),("b1","K",258,450,-227,42,-32,18,"e"),("c0","K",-320,644,50,58,0,20,"p"),("c1","K",-246,617,100,46,0,18,"p"),("d0","K",190,580,-60,58,0,20,"p")),
"200":(("a0","K",-310,505,-245,95,-30,34,"e"),("a1","K",-230,560,-172,70,45,30,"e"),("c0","K",-280,632,60,95,0,34,"p"),("c1","K",180,567,-70,85,0,32,"p")),
"500":()}
def order(natural,over):
    """🗃️ The paint order of a part per view: its nearest coordinate, unless the row names another one."""
    return tuple(n if o is None else o for n,o in zip(natural,over))
def part(k,id,bone,ink,axis,slot,rows,exp=12,role="body",over=(None,None,None)):
    """🥖️ One loft typed in rest-pose millimetres `(x, y, z, half, half)`, painted in the side elevation as it is seen from the right."""
    rows=[(x/1000,y/1000+k.lift[1],z/1000,r/1000,t/1000) for x,y,z,r,t in rows]
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=order((reach(2,-1),reach(0,1),reach(1,1)),over),material=M[slot],role=role)
def tube(k,id,bone,ink,slot,a,b,r,t=None,role="body",over=(None,None,None)):
    """🥢️ A round member between two typed points in rest-pose millimetres; with an end radius of zero a tapered pen stroke."""
    t=r if t is None else t
    a,b=[(p[0]/1000,p[1]/1000+k.lift[1],p[2]/1000) for p in (a,b)]
    r,t=r/1000,t/1000
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=order((max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),over),role=role,material=M[slot])
def point(cell):
    return tuple(float(v) for v in cell.split(","))
def frame(k,s):
    """🧱️ Frame, deck, gate, rack and feet as square bars lofted along their longest side, then the round members."""
    for row in BARS.strip().splitlines():
        limits,id,bone,ink,slot,*spans=row.split()
        if s not in limits.split("/"):
            continue
        spans=[point(cell) for cell in spans]
        centre=[(a+b)/2 for a,b in spans]
        half=[(b-a)/2 for a,b in spans]
        along=half.index(max(half))
        across=[half[i] for i in range(3) if i!=along]
        ends=[[*centre[:along],end,*centre[along+1:],*across] for end in spans[along]]
        part(k,id,bone,ink,"xyz"[along],int(slot),ends)
    for row in TUBES.strip().splitlines():
        limits,id,bone,ink,slot,r,a,b=row.split()
        if limits=="all" or s in limits.split("/"):
            tube(k,id,bone,ink,int(slot),point(a),point(b),float(r))
    for side,z in (("r",-335),("l",335)):
        if s!="500":
            part(k,"skid-"+side,"chassis","K","x",0,[(400,255,z,5,15),(495,241,z,20,15),(530,237,z,8,15)])
def mesh(k,s):
    """🕸️ The see-through mesh: every wire a black stroke of its own without a key line; on the right side the field between the third and the fourth upright is pushed in, sags and hangs free of the top rail."""
    if s not in WIRES:
        return
    r,table=WIRES[s]
    for row in table.strip().splitlines():
        id,bone,a,b=row.split()
        tube(k,"wire-"+id,bone,"K",1,point(a),point(b),r,role="texture")
    if s in ("50","100"):
        r={"50":8,"100":11}[s]
        tube(k,"crease-low","chassis","K",1,(-140,292,-290),(-143,600,-288),r-1,r,role="texture")
        tube(k,"crease-high","chassis","K",1,(-143,600,-288),(-140,{"50":914,"100":908}[s],-284),r,r+2,role="texture")
    if s=="50":
        for id,a,b,r in (("patch-0",(492,415,115),(492,415,225),5),("patch-1",(492,525,115),(492,525,225),5),("patch-2",(492,415,115),(492,525,115),5),("patch-3",(492,415,225),(492,525,225),5),("patch-4",(495,415,115),(495,525,225),5),("patch-5",(495,525,115),(495,415,225),5)):
            tube(k,id,"gate","K",1,a,b,r,role="texture")
    if s=="100":
        part(k,"patch","gate","W","z",1,[(494,470,85,4,60),(494,470,205,4,60)])
        tube(k,"patch-a","gate","K",1,(502,425,100),(502,515,190),9,role="texture")
        tube(k,"patch-b","gate","K",1,(502,515,100),(502,425,190),9,role="texture")
def heap(k,s):
    """🍂 The leaf load as hand-placed lumps with flat undersides on the deck: in the drawing they share one black outline and one tone, in the body every lump keeps its own hull."""
    rise=((0,1),(.4,.95),(.72,.74),(.92,.42),(1,.14))
    near=(.306,.461,.688)
    grow=PEN[s]
    for name,x,z,rx,rz,h in HEAP[s]:
        rows=[(x/1000,(302+h*u)/1000+k.lift[1],z/1000,rx*v/1000,rz*v/1000) for u,v in rise]
        if k.m:
            k.loft("leaf-"+name,"leaves","tone-light","y",rows,e=2,material=M[5])
        else:
            k.loft("leaf-"+name+"-line","leaves","black","y",[(a,b+(grow/1000 if i else 0),c,r+grow/1000,t+grow/1000) for i,(a,b,c,r,t) in enumerate(rows)],e=2,z=tuple(v-.002 for v in near),role="texture",material=M[5])
            k.loft("leaf-"+name,"leaves","tone-light","y",rows,e=2,z=tuple(v-.001 for v in near),role="texture",material=M[5])
    for name,ink,x,y,z,reach,lean,half,seen in LEAVES[s]:
        over=tuple(depth+.001 if view in seen else near_-.003 for view,depth,near_ in zip("efp",near,near))
        part(k,"litter-"+name,"leaves",ink,"x",5,[(x-reach,y-lean,z,.5,.5),(x-reach*.1,y,z,half,half),(x+reach,y+lean,z,.5,.5)],exp=2,role="texture",over=over)
def wheels(k,s):
    """🛞️ Two fat black tyres and the odd pair of rims: the right one toned (faded red) and chipped, the left one white (galvanised), all on their own wheel bones."""
    for side,z,out in (("r",-430,-1),("l",430,1)):
        bone="wheel-"+side
        rows=[(0,200,z-50,172,172),(0,200,z-28,200,200),(0,200,z+28,200,200),(0,200,z+50,172,172)] if s in ("50","100") else [(0,200,z-50,200,200),(0,200,z+50,200,200)]
        part(k,"tyre-"+side,bone,"K","z",3,rows,exp=2)
        proud={"50":53,"100":55,"200":57,"500":58}[s]
        part(k,"rim-"+side,bone,"D" if side=="r" and s!="500" else "W","z",4 if side=="r" else 0,[(0,200,z-proud,113,113),(0,200,z+proud,113,113)],exp=2)
        if s in ("50","100"):
            part(k,"hub-"+side,bone,"K","z",0,[(0,200,z-58,30,30),(0,200,z+58,30,30)],exp=2)
        if s=="50":
            face=z+out*55
            for i,(x,y) in enumerate(((48,248),(-48,248),(-48,152),(48,152))):
                part(k,f"hole-{side}-{i}",bone,"K","z",0,[(x,y,face-1,13,13),(x,y,face+1,13,13)],exp=2,role="texture")
    if s=="50":
        for i,(a,b,r) in enumerate((((-86,254,-485),(-60,284,-485),11),((20,99,-485),(62,115,-485),12),((94,232,-485),(100,206,-485),9))):
            tube(k,f"chip-{i}","wheel-r","W",4,a,b,r,2,role="texture")
        part(k,"mud","wheel-r","L","x",3,[(-140,92,-481,4,2),(-90,52,-481,17,2),(-20,32,-481,16,2),(50,38,-481,3,2)],exp=3,role="texture",over=(.482,None,None))
def rake(k,s):
    """🪮 The fan of the leaf rake as separate spring tines you look through, at 1:500 one black fan."""
    if s=="500":
        part(k,"rake-fan","rake","K","y",7,[(-635,1450,-400,16,14),(-635,1703,-400,194,14),(-635,1770,-400,70,14)])
        return
    r,t,table=TINES[s]
    for i,(x0,y0,x1,y1) in enumerate(table):
        tube(k,f"tine-{i}","rake","K",7,(x0,y0,-400),(x1,y1,-400),r,t,role="texture")
def traces(k,s):
    """🩹 Rust runs under the welds, scuffs on a leg, torn grips, the split rake handle and leaves caught in the mesh."""
    if s!="50":
        return
    for id,bone,ink,slot,a,b,r in (("rust-0","chassis","K",0,(485,958,-351),(488,868,-351),7),("rust-1","chassis","K",0,(-628,256,-351),(-630,176,-351),6),("rust-2","chassis","K",0,(501,962,336),(501,850,338),7),("rust-3","chassis","K",0,(501,330,-332),(501,268,-334),6),("rust-4","chassis","K",0,(501,288,-190),(501,262,-190),7),
        ("scuff-0","chassis","K",0,(-648,60,-351),(-624,86,-351),5),("scuff-1","chassis","K",0,(-648,92,-351),(-626,116,-351),5),
        ("tear-r","chassis","W",3,(-776,1037,-70),(-784,1037,-170),6),("tear-l","chassis","W",3,(-784,1037,90),(-778,1037,200),6),
        ("split","rake","K",6,(-638,410,-413),(-632,700,-413),6)):
        tube(k,id,bone,ink,slot,a,b,r,0,role="texture")
    for i,(x,y,ink) in enumerate(((-460,318,"K"),(256,322,"K"),(424,704,"K"),(-566,742,"K"))):
        part(k,f"caught-{i}","chassis",ink,"x",5,[(x-34,y-8,-341,.5,.5),(x-4,y,-341,13,5),(x+34,y+12,-341,.5,.5)],exp=2,role="texture")
def figure(k,s):
    wheels(k,s)
    frame(k,s)
    heap(k,s)
    mesh(k,s)
    rake(k,s)
    traces(k,s)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)

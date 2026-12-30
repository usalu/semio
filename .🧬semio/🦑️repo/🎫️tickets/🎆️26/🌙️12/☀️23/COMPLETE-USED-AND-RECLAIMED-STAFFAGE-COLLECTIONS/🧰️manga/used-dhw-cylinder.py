"""🛢️ A tall white storage cylinder under a black cap stands strapped with one black band on a pallet; its flange gapes black beside the toned lid, four capped stubs line its side, a black hand truck waits behind."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-dhw-cylinder"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["casing-sheet","cover-plastic","flange-steel","zinc-steel","webbing","magnesium","pallet-pine","tank-inside","truck-steel","tyre-rubber"]
SHEET,COVER,IRON,ZINC,WEB,ANODE,PINE,INSIDE,STEEL,TYRE=range(10)
NOTES=text("A tall white storage cylinder under a black cap stands strapped with one black band on a pallet; its flange gapes black beside the toned lid, four capped stubs line its side, a black hand truck waits behind.","Ein hoher weißer Speicher unter schwarzer Haube steht mit einem schwarzen Band verzurrt auf einer Palette; sein Flansch klafft schwarz neben dem getönten Deckel, vier verschlossene Stutzen reihen sich an der Seite, dahinter wartet eine schwarze Sackkarre.")
DECISIONS=bilingual_decisions([
["White casing with one hard black shadow plane and tapered strokes along it, black cap with a toned top and white glints, black strap with a white ratchet; a light-toned flange rim with seven empty bolt holes round a black bore, the dark-toned lid beside it on its one bolt; white caps on black stubs, black dial with a white face. Lime crust and light-toned lime runs, a torn label ghost, scratches, the rub mark of the strap, the anode eaten to its wire and a chipped truck tube.","Weißer Mantel mit einer harten schwarzen Schattenfläche und spitzen Strichen daran, schwarze Haube mit getönter Oberseite und weißen Glanzlichtern, schwarzer Gurt mit weißer Ratsche; ein hell getönter Flanschrand mit sieben leeren Schraubenlöchern um eine schwarze Öffnung, der dunkel getönte Deckel daneben an seiner einen Schraube; weiße Kappen auf schwarzen Stutzen, schwarzes Thermometer mit weißem Blatt. Kalkkruste und hell getönte Kalkläufer, der Rest eines abgerissenen Schilds, Kratzer, die Scheuerspur des Gurts, die bis auf den Draht zerfressene Anode und ein abgeplatztes Karrenrohr."],
["White casing with a black shadow plane, black cap with a toned top, black strap with a white ratchet, a white flange ring round a black bore beside the dark-toned lid, four black caps; one lime run, one label ghost and one scratch per face; the pallet is one white slab with black gaps on toned blocks.","Weißer Mantel mit schwarzer Schattenfläche, schwarze Haube mit getönter Oberseite, schwarzer Gurt mit weißer Ratsche, ein weißer Flanschring um eine schwarze Öffnung neben dem dunkel getönten Deckel, vier schwarze Kappen; ein Kalkläufer, ein Schildrest und ein Kratzer je Seite; die Palette ist eine weiße Platte mit schwarzen Fugen auf getönten Klötzen."],
["White cylinder with a black shadow plane between a black cap and a black pallet with a white deck, one black strap, a black open flange beside its white lid, four black dots and a truck of black strokes; one scratch.","Weißer Zylinder mit schwarzer Schattenfläche zwischen schwarzer Haube und schwarzer Palette mit weißem Deck, ein schwarzer Gurt, ein schwarzer offener Flansch neben seinem weißen Deckel, vier schwarze Punkte und eine Karre aus schwarzen Strichen; ein Kratzer."],
["A sign: a white drum with a black cap and a black belt on a black slab with a white deck, one black mouth ahead, a black truck behind.","Ein Zeichen: eine weiße Trommel mit schwarzer Haube und schwarzem Gürtel auf schwarzer Platte mit weißem Deck, vorn ein schwarzer Mund, hinten eine schwarze Karre."]],
["True cylinder of 600 by 1750 mm, true pallet, flange, lid and truck; strap 3 mm thick down to 1:100, 10 mm at 1:200; stubs 48 mm in one piece at 1:100 and 50 mm at 1:200; at 1:500 cap 150 mm high, belt 100 mm high and truck tubes 75 mm wide.","Wahrer Zylinder von 600 mal 1750 mm, wahre Palette, wahrer Flansch, Deckel und wahre Karre; Gurt bis 1:100 3 mm dick, bei 1:200 10 mm; Stutzen 48 mm in einem Stück bei 1:100 und 50 mm bei 1:200; bei 1:500 Haube 150 mm und Gürtel 100 mm hoch, Karrenrohre 75 mm breit."],
["Coil and tank inside the closed casing, nails of the pallet, text on label and dial; bolt holes, lime crust, strap rub and axle from 1:100; dial, ratchet, anode, label and lime from 1:200; lid, stubs, strap legs, grips and toe plate at 1:500.","Wendel und Behälter im geschlossenen Mantel, Nägel der Palette, Schrift auf Schild und Thermometer; Schraubenlöcher, Kalkkruste, Scheuerspur und Achse ab 1:100; Thermometer, Ratsche, Anode, Schild und Kalk ab 1:200; Deckel, Stutzen, Gurtstränge, Griffe und Schaufel bei 1:500."])
VOLUME_DECISIONS=DECISIONS
BASE=144
def ring(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def circle(a,b,r,n=36):
    return ring([((a+r*math.sin(math.tau*i/n))/1000,(b+r*math.cos(math.tau*i/n))/1000) for i in range(n)])
def slab(k,id,bone,ink,slot,x,y,z,role="body",views="efp"):
    """🧱️ One sharp box of the pallet from its three spans in millimetres, with its rectangle in the named views."""
    (x0,x1),(y0,y1),(z0,z1)=[(v[0]/1000,v[1]/1000) for v in (x,y,z)]
    k.box(id,bone,SWATCH[ink],((x0+x1)/2,(y0+y1)/2,(z0+z1)/2),(x1-x0,y1-y0,z1-z0),material=M[slot],role=role)
    if "e" in views:
        k.el(id,bone,P([(x0,y0),(x1,y0),(x1,y1),(x0,y1)]),SWATCH[ink],role=role,z=-z0)
    if "f" in views:
        k.fr(id,bone,P([(z0,y0),(z1,y0),(z1,y1),(z0,y1)]),SWATCH[ink],role=role,z=x1)
    if "p" in views:
        k.pl(id,bone,P([(x0,z0),(x1,z0),(x1,z1),(x0,z1)]),SWATCH[ink],role=role,z=y1)
def beam(k,id,ink,slot,axis,x,y,z,role="body",bone="truck"):
    """🛒 One sharp box on a tilting bone: its drawing is the projected body, so it leans in every view."""
    lo,hi=[v[0]/1000 for v in (x,y,z)],[v[1]/1000 for v in (x,y,z)]
    c,h=[(a+b)/2 for a,b in zip(lo,hi)],[(b-a)/2 for a,b in zip(lo,hi)]
    k.box(id,bone,SWATCH[ink],tuple(c),tuple(2*v for v in h),material=M[slot],role=role)
    i="xyz".index(axis)
    r,t={"x":(h[1],h[2]),"y":(h[0],h[2]),"z":(h[0],h[1])}[axis]
    ends=[tuple(c[:i]+[v]+c[i+1:])+(r,t) for v in (lo[i],hi[i])]
    k.loft(id,bone,SWATCH[ink],axis,ends,e=12,z=(-lo[2],hi[0],hi[1]),role=role,material=M[slot],d3=False)
def turned(k,id,ink,slot,rows,front=None,role="body"):
    """🏺️ One part turned about the cylinder axis, rows `(height above the deck, radius)`; `front` is its paint order there where the leaning casing hides it or bares it."""
    rows=[((y+BASE)/1000,r/1000) for y,r in rows]
    r=max(r for _,r in rows)
    if k.m and len(rows)==2:
        k.m.ext(id,"tank",SWATCH[ink],"top",circle(0,0,rows[0][1]*1000,60),rows[0][0],rows[1][0],material=M[slot],role=role)
    elif k.m:
        k.m.rev(id,"tank",SWATCH[ink],(0,0,0),(0,1,0),[(rows[0][0],0),*rows,(rows[-1][0],0)],material=M[slot],role=role)
    k.loft(id,"tank",SWATCH[ink],"y",[(0,y,0,r_,r_) for y,r_ in rows],e=2,z=(r,front/1000 if front else r,max(y for y,_ in rows)),role=role,material=M[slot],d3=False)
def facing(x):
    """🔭 The paint order in plan of a part on the front: over the casing, which bares it when it leans back, and under the cap, which hides it upright."""
    return 1.805+x/10000
def coin(k,id,bone,ink,slot,x,y,z,r,role="body",rz=None):
    """🪙 A disc that looks ahead, between two distances ahead."""
    rz=rz or r
    k.loft(id,bone,SWATCH[ink],"x",[(v/1000,(y+BASE)/1000,z/1000,r/1000,rz/1000) for v in x],e=2,z=((rz-z)/1000,x[1]/1000,facing(x[1])),role=role,material=M[slot])
def lip(k,id,ink,slot,x,outer,inner,role="body"):
    """⭕️ An open ring that looks ahead round the bore."""
    if k.m:
        k.m.ext(id,"tank",SWATCH[ink],"front",circle(300+BASE,0,outer),x[0]/1000,x[1]/1000,holes=[circle(300+BASE,0,inner)],material=M[slot],role=role)
    k.loft(id,"tank",SWATCH[ink],"x",[(v/1000,.444,0,outer/1000,outer/1000) for v in x],e=2,z=(outer/1000,x[1]/1000,facing(x[1])),role=role,material=M[slot],d3=False)
def rod(k,id,bone,ink,slot,x,y,z,r,role="body"):
    """🪈️ A round piece across the asset, `y` above the ground."""
    k.loft(id,bone,SWATCH[ink],"z",[(x/1000,y/1000,v/1000,r/1000,r/1000) for v in z],e=2,z=(-min(z)/1000,(x+r)/1000,(y+r)/1000),role=role,material=M[slot])
def belt(k,outer,inner,y0,y1,role="texture"):
    """🎗️ The strap round the girth as an open ring."""
    a,b,r=(y0+BASE)/1000,(y1+BASE)/1000,outer/1000
    if k.m:
        k.m.ext("strap-hoop","strap-hoop","black","top",circle(0,0,outer,48),a,b,holes=[circle(0,0,inner,48)],material=M[WEB],role=role)
    k.loft("strap-hoop","strap-hoop","black","y",[(0,y,0,r,r) for y in (a,b)],e=2,z=(r+.001,r+.001,None),material=M[WEB],role=role,d3=False)
    edge=lambda q:[(q*math.cos(math.tau*i/40)/1000,q*math.sin(math.tau*i/40)/1000) for i in range(41)]
    k.pl("strap-hoop","strap-hoop",P(edge(outer)+edge(inner)[::-1]),"black",role=role,z=b)
def legs(k,half,thick,role="body"):
    """🪢 Both strap strands, typed along their own inclined bones."""
    for side,sign,depth in (("l",-1,(-.304,.6,1.044)),("r",1,(.354,0,1.044))):
        k.limb(f"strap-leg-{side}",f"strap-leg-{side}","black",[(u,sign*thick/2000,0,thick/2000,half/1000) for u in (.002,1.08)],e=12,z=depth,role=role,material=M[WEB])
def ratchet(k,ink,u,w,v,name="ratchet",lift=0,role="body"):
    k.limb(name,"strap-leg-r",SWATCH[ink],[(a/1000,(v[0]+v[1])/2000,0,(v[1]-v[0])/2000,w/1000) for a in u],e=12,z=(.359+lift,.01+lift,1.05+lift),role=role,material=M[ZINC])
def shade(k,a0,a1,y0,y1,proud):
    """🌗️ The hard shadow plane on the casing between two angles from ahead towards the left."""
    arc=lambda r,a,b:[(r*math.cos(math.radians(a+(b-a)*i/9))/1000,r*math.sin(math.radians(a+(b-a)*i/9))/1000) for i in range(10)]
    pts=arc(300+proud,a0,a1)+arc(280,a1,a0)
    a,b=(y0+BASE)/1000,(y1+BASE)/1000
    if k.m:
        k.m.ext("casing-shade","tank","black","top",ring([(z,x) for x,z in pts]),a,b,material=M[SHEET],role="texture")
    for n,(p,q) in enumerate(((a0,57),(53,75),(70,98))):
        half=(300+proud)*math.sin(math.radians((q-p)/2))
        patch(k,f"casing-shade-{n+1}","K",SHEET,(p+q)/2,((y0,half,0),(y1,half,0)),"f",over=-2,thick=1,proud=proud+1,d3=False)
def patch(k,id,ink,slot,deg,rows,view,r=300,over=0,thick=4,proud=2,bone="tank",d3=True):
    """🏷️ A thin plate lying tangent on the casing, rows `(height above the deck, half width, shift along the tangent)`: lime run, label ghost or glint."""
    c,s=math.cos(math.radians(deg)),math.sin(math.radians(deg))
    q=r+proud-thick
    cols=((-s,0,c),(c,0,s),(0,1,0))
    at=[((q*c-u*s)/1000,(y+BASE)/1000,(q*s+u*c)/1000) for y,_,u in rows]
    body=lambda points,turn:[{"at":list(p),"rx":w/1000,"ry":thick/1000,"exponent":12,"rotation":turn} for p,(_,w,_) in zip(points,rows)]
    if k.m and d3:
        k.m.put(id,bone,SWATCH[ink],"loft",{"sections":body(at,_quat([[v[i] for v in cols] for i in range(3)])),"capStart":True,"capEnd":True},role="texture",material=M[slot])
    if k.a:
        f=k.frames[bone]
        z=(303+over)/1000
        k._shape((z if view=="e" else None,z if view=="f" else None,facing(over+300) if id.startswith(("casing-shade","lime-run-flange")) else None),id,bone,SWATCH[ink],"texture",None,body([k.local(bone,p) for p in at],_quat([[_dot(f[a],v) for v in cols] for a in "uvw"])))
def scuff(k,id,ink,a,b,w,view,r=300,over=0):
    """🖌️ One tapered stroke on the casing from `(angle, height)` to `(angle, height)`."""
    p,q=[(r*math.cos(math.radians(d))/1000,(y+BASE)/1000,r*math.sin(math.radians(d))/1000) for d,y in (a,b)]
    z=(304+over)/1000
    k.cone(id,"tank",SWATCH[ink],p,q,w/1000,0.0,z=(z if view=="e" else None,z if view=="f" else None,None),material=M[SHEET])
def top(k,id,ink,a,b,w,y=1722):
    """✨️ One tapered glint on the cap, between two points `(ahead, left)`."""
    p,q=[(x/1000,(y+BASE)/1000,z/1000) for x,z in (a,b)]
    k.cone(id,"tank",SWATCH[ink],p,q,w/1000,0.0,z=(None,None,(y+BASE+3)/1000),material=M[COVER])
def grain(k,id,a,b,w):
    """🪵 One tapered stroke on the deck of the pallet."""
    p,q=[(x/1000,.144,z/1000) for x,z in (a,b)]
    k.cone(id,"pallet","black",p,q,w/1000,0.0,z=(None,None,.146),material=M[PINE])
def fifty(k):
    for n,z,ink in ((1,(-400,-255),"W"),(2,(-214,-114),"W"),(3,(-72,72),"L"),(4,(114,214),"W"),(5,(255,400),"W")):
        slab(k,f"deck-board-{n}","pallet",ink,PINE,(-600,600),(122,144),z)
    for n,x in enumerate(((-600,-455),(-72,72),(455,600))):
        slab(k,f"cross-board-{n+1}","pallet","K",PINE,x,(100,122),(-400,400),role="texture")
        for m,z in enumerate(((-400,-300),(-72,72),(300,400))):
            slab(k,f"block-{n+1}{m+1}","pallet","L",PINE,x,(22,100),z)
    for m,z in enumerate(((-400,-300),(-72,72),(300,400))):
        slab(k,f"bottom-board-{m+1}","pallet","K",PINE,(-600,600),(0,22),z,role="texture")
    grain(k,"grain-1",(-560,-340),(-330,-332),4)
    grain(k,"grain-2",(560,-300),(400,-306),4)
    grain(k,"grain-3",(-580,350),(-390,342),5)
    grain(k,"grain-4",(585,-176),(430,-170),4)
    turned(k,"standing-ring","K",COVER,((0,220),(50,220)),front=300.5)
    turned(k,"casing","W",SHEET,((50,300),(1660,300)))
    shade(k,40,100,50,1660,1)
    turned(k,"top-cover","K",COVER,((1660,300),(1690,295),(1710,275),(1720,240)),front=299)
    turned(k,"top-plane","D",COVER,((1718,226),(1722,226)),role="texture")
    top(k,"top-glint-1","W",(-176,52),(-70,166),9)
    top(k,"top-glint-2","W",(-186,14),(-160,82),6)
    turned(k,"outlet","K",ZINC,((1720,17),(1729,17)))
    turned(k,"outlet-cap","W",ZINC,((1728,24),(1750,24)))
    patch(k,"cover-glint-side","W",COVER,-118,((1666,34,0),(1684,26,0)),"e",over=2,thick=3)
    patch(k,"cover-glint-front","W",COVER,-32,((1666,34,0),(1684,26,0)),"f",over=2,thick=3)
    for name,h in (("cold-inlet",120),("coil-return",300),("coil-flow",800),("circulation",1100)):
        rod(k,"stub-"+name,"tank","K",ZINC,0,h+BASE,(-336,-290),17)
        rod(k,"cap-"+name,"tank","W",ZINC,0,h+BASE,(-360,-335),24)
        rod(k,"socket-"+name,"tank","K",ZINC,0,h+BASE,(-361,-359),10,role="texture")
    coin(k,"dial-rim","tank","K",ZINC,(292,315),1200,0,40)
    coin(k,"dial-face","tank","W",ZINC,(314,316),1200,0,29,role="texture")
    k.cone("dial-needle","tank","black",(.317,1.334,.010),(.317,1.366,-.016),.006,0.0,z=(None,.319,None),material=M[ZINC])
    lip(k,"flange-neck","K",IRON,(255,346),70,60)
    coin(k,"tank-mouth","tank","K",INSIDE,(256,322),300,0,61,role="texture")
    lip(k,"flange-rim","L",IRON,(345,360),90,55)
    if k.a:
        coin(k,"flange-bore","tank","K",INSIDE,(359.2,360.2),300,0,55,role="texture")
    coin(k,"lime-crust","tank","W",IRON,(320,328),268,-6,13,role="texture",rz=32) if k.m else coin(k,"lime-crust","tank","W",IRON,(359.4,360.6),262,-6,11,role="texture",rz=28)
    coin(k,"flange-lid","cover","D",IRON,(360,372),300,150,90)
    coin(k,"lid-pivot-bolt","cover","K",ZINC,(371,380),300,75,10,role="texture")
    for n,d in enumerate((45,90,135,180,225,270,315)):
        c,s=75*math.cos(math.radians(d)),75*math.sin(math.radians(d))
        coin(k,f"rim-hole-{n+1}","tank","K",IRON,(359,361),300+s,c,6,role="texture")
        coin(k,f"lid-hole-{n+1}","cover","K",IRON,(371,373),300+s,150-c,6,role="texture")
    patch(k,"lime-run-flange","L",SHEET,-3,((58,7,-16),(96,20,-10),(150,34,-2),(212,44,0)),"f")
    patch(k,"lime-run-flange-drip","L",SHEET,8,((112,5,4),(150,14,2),(212,20,0)),"f")
    scuff(k,"lime-line-1","K",(-9,196),(-7,84),4,"f")
    scuff(k,"lime-line-2","K",(3,190),(2,118),4,"f")
    patch(k,"lime-run-circulation","L",SHEET,-90,((978,6,-6),(1024,17,-2),(1080,25,0)),"e")
    patch(k,"lime-run-coil-flow","L",SHEET,-90,((612,6,8),(690,17,3),(780,26,0)),"e")
    patch(k,"lime-run-coil-return","L",SHEET,-90,((178,8,-6),(224,18,0),(280,25,0)),"e")
    patch(k,"label-ghost","L",SHEET,-104,((1310,54,0),(1412,54,0),(1450,34,-20)),"e")
    scuff(k,"label-tear","K",(-94.5,1420),(-99,1452),5,"e")
    for n,(a,b,w) in enumerate((((-68,1430),(-57,1520),6),((-64,1420),(-55,1496),5),((-60,1412),(-54,1462),4))):
        scuff(k,f"scratch-side-{n+1}","K",a,b,w,"e")
    for n,(a,b,w) in enumerate((((-40,610),(-28,700),6),((-36,602),(-26,678),5),((-31,596),(-24,650),4))):
        scuff(k,f"scratch-front-{n+1}","K",a,b,w,"f")
    scuff(k,"strap-rub-1","K",(-24,846),(-11,850),5,"f")
    scuff(k,"strap-rub-2","K",(12,858),(0,852),5,"f")
    scuff(k,"strap-rub-3","K",(-122,858),(-109,852),5,"e")
    for n,(d,y0,y1,w) in enumerate(((36,1640,1060,8),(31,1600,1330,6),(36.5,480,850,7))):
        scuff(k,f"round-front-{n+1}","K",(d,y0),(d,y1),w,"f")
    for n,(d,y0,y1,w) in enumerate(((-20,1640,1400,7),(-26,1610,1470,6),(-20,640,860,6))):
        scuff(k,f"round-side-{n+1}","K",(d,y0),(d,y1),w,"e")
    belt(k,304,299,900,950)
    legs(k,25,3)
    ratchet(k,"W",(300,420),30,(3,33))
    ratchet(k,"K",(338,362),31,(4,35),name="ratchet-drum",lift=.002,role="texture")
    rod(k,"anode-head","anode","K",ANODE,470,164,(-200,-180),20)
    for n,(z,r) in enumerate((((-180,-160),14),((-160,50),12),((50,180),8),((180,300),4))):
        rod(k,f"anode-rod-{n+1}","anode","K",ANODE,470,164,z,r)
    for name,s in (("l",1),("r",-1)):
        z=lambda a,b:(a,b) if s>0 else (-b,-a)
        beam(k,"truck-rail-"+name,"K",STEEL,"y",(-1025,-995),(0,1158),z(155,185))
        beam(k,"truck-grip-"+name,"K",TYRE,"x",(-1150,-995),(1158,1188),z(155,185))
        rod(k,"wheel-"+name,"truck","K",TYRE,-1020,108,z(215,265),108)
        rod(k,"wheel-hub-"+name,"truck","W",ZINC,-1020,108,z(264,267),46,role="texture")
        rod(k,"wheel-nut-"+name,"truck","K",ZINC,-1020,108,z(266,269),14,role="texture")
    beam(k,"truck-chip","W",STEEL,"y",(-1021,-999),(486,590),(-187,-184),role="texture")
    for n,y in enumerate(((258,298),(628,668),(1008,1048))):
        beam(k,f"truck-bar-{n+1}","K",STEEL,"z",(-995,-980),y,(-185,185))
    beam(k,"truck-toe","L",STEEL,"x",(-995,-680),(0,8),(-185,185))
    rod(k,"truck-axle","truck","K",ZINC,-1020,108,(-216,216),12)
def hundred(k):
    slab(k,"deck","pallet","W",PINE,(-600,600),(100,144),(-400,400))
    for n,z in enumerate(((-250,-218),(-108,-78),(78,108),(218,250))):
        slab(k,f"deck-gap-{n+1}","pallet","K",PINE,(-598,598),(143,146),z,role="texture",views="p")
    for n,x in enumerate(((-600,-455),(-72,72),(455,600))):
        for m,z in enumerate(((-400,-300),(-72,72),(300,400))):
            slab(k,f"block-{n+1}{m+1}","pallet","L",PINE,x,(22,100),z)
    for m,z in enumerate(((-400,-300),(-72,72),(300,400))):
        slab(k,f"bottom-board-{m+1}","pallet","K",PINE,(-600,600),(0,22),z,role="texture")
    turned(k,"standing-ring","K",COVER,((0,220),(50,220)),front=300.5)
    turned(k,"casing","W",SHEET,((50,300),(1660,300)))
    shade(k,42,100,50,1660,3)
    turned(k,"top-cover","K",COVER,((1660,300),(1700,285),(1720,240)),front=299)
    turned(k,"top-plane","D",COVER,((1716,214),(1724,214)),role="texture")
    top(k,"top-glint","W",(-168,36),(-52,160),14,y=1725)
    turned(k,"outlet","K",ZINC,((1720,24),(1750,24)))
    for name,h in (("cold-inlet",120),("coil-return",300),("coil-flow",800),("circulation",1100)):
        rod(k,"cap-"+name,"tank","K",ZINC,0,h+BASE,(-360,-290),24)
    coin(k,"dial-rim","tank","K",ZINC,(292,314),1200,0,42)
    coin(k,"dial-face","tank","W",ZINC,(312,317),1200,0,25,role="texture")
    lip(k,"flange-neck","K",IRON,(255,342),86,60)
    coin(k,"tank-mouth","tank","K",INSIDE,(256,318),300,0,61,role="texture")
    lip(k,"flange-rim","W",IRON,(340,360),92,55)
    if k.a:
        coin(k,"flange-bore","tank","K",INSIDE,(359.2,360.2),300,0,55,role="texture")
    coin(k,"flange-lid","cover","D",IRON,(360,375),300,150,90)
    coin(k,"lid-pivot-bolt","cover","K",ZINC,(374,382),300,75,14,role="texture")
    patch(k,"lime-run-flange","L",SHEET,-2,((62,14,-12),(120,36,-4),(206,48,0)),"f",thick=6,proud=4)
    patch(k,"lime-run-coil-flow","L",SHEET,-90,((600,12,8),(690,28,2),(772,38,0)),"e",thick=6,proud=4)
    patch(k,"label-ghost","L",SHEET,-104,((1300,58,0),(1420,58,0),(1462,34,-24)),"e",thick=6,proud=4)
    scuff(k,"scratch-side","K",(-68,1400),(-55,1510),11,"e",r=302)
    scuff(k,"scratch-front","K",(-41,590),(-27,710),11,"f",r=302)
    scuff(k,"round-front","K",(35,1640),(35,1080),12,"f",r=300)
    scuff(k,"round-side","K",(-20,1640),(-20,1380),11,"e",r=300)
    belt(k,305,298,900,950)
    legs(k,25,3)
    ratchet(k,"W",(296,424),32,(3,35))
    rod(k,"anode-head","anode","K",ANODE,470,164,(-200,-168),20)
    rod(k,"anode-rod-1","anode","K",ANODE,470,164,(-168,60),12)
    rod(k,"anode-rod-2","anode","K",ANODE,470,164,(60,300),8)
    for name,s in (("l",1),("r",-1)):
        z=lambda a,b:(a,b) if s>0 else (-b,-a)
        beam(k,"truck-rail-"+name,"K",STEEL,"y",(-1025,-995),(0,1158),z(155,185))
        beam(k,"truck-grip-"+name,"K",TYRE,"x",(-1150,-995),(1158,1188),z(155,185))
        rod(k,"wheel-"+name,"truck","K",TYRE,-1020,108,z(208,265),108)
        rod(k,"wheel-hub-"+name,"truck","W",ZINC,-1020,108,z(263,269),48,role="texture")
    beam(k,"truck-bar-1","K",STEEL,"z",(-995,-980),(258,308),(-185,185))
    beam(k,"truck-bar-2","K",STEEL,"z",(-995,-980),(988,1038),(-185,185))
    beam(k,"truck-toe","W",STEEL,"x",(-995,-680),(0,15),(-185,185))
def two_hundred(k):
    slab(k,"deck","pallet","K",PINE,(-600,600),(100,138),(-400,400),role="texture")
    slab(k,"deck-top","pallet","W",PINE,(-574,574),(138,144),(-374,374),role="texture",views="p")
    for m,z in enumerate(((-400,-300),(-72,72),(300,400))):
        slab(k,f"runner-{m+1}","pallet","K",PINE,(-600,600),(0,100),z,role="texture")
    turned(k,"standing-ring","K",COVER,((0,220),(50,220)),front=300.5,role="texture")
    turned(k,"casing","W",SHEET,((50,300),(1650,300)))
    shade(k,44,100,50,1650,6)
    turned(k,"top-cover","K",COVER,((1650,300),(1680,296),(1720,250)),front=299)
    turned(k,"top-plane","D",COVER,((1712,190),(1728,190)),role="texture")
    turned(k,"outlet","K",ZINC,((1720,25),(1750,25)),role="texture")
    for name,h in (("cold-inlet",120),("coil-return",300),("coil-flow",790),("circulation",1110)):
        rod(k,"cap-"+name,"tank","K",ZINC,0,h+BASE,(-360,-290),25,role="texture")
    lip(k,"flange-neck","K",IRON,(255,360),90,58,role="texture")
    coin(k,"tank-mouth","tank","K",INSIDE,(256,310),300,0,60,role="texture")
    coin(k,"flange-lid","cover","W",IRON,(360,390),300,156,90)
    scuff(k,"scratch-side","K",(-70,1310),(-54,1480),20,"e",r=301)
    belt(k,308,284,895,955)
    legs(k,25,10)
    for name,s in (("l",1),("r",-1)):
        z=lambda a,b:(a,b) if s>0 else (-b,-a)
        beam(k,"truck-rail-"+name,"K",STEEL,"y",(-1025,-980),(0,1188),z(165,210),role="texture")
        beam(k,"truck-grip-"+name,"K",TYRE,"x",(-1150,-1025),(1148,1188),z(165,210),role="texture")
        rod(k,"wheel-"+name,"truck","K",TYRE,-1020,108,z(210,265),108,role="texture")
    beam(k,"truck-bar","K",STEEL,"z",(-1020,-985),(958,1038),(-165,165),role="texture")
    beam(k,"truck-toe","W",STEEL,"x",(-980,-680),(0,30),(-210,210))
def sign(k):
    slab(k,"deck","pallet","K",PINE,(-600,600),(0,130),(-400,400),role="texture")
    slab(k,"deck-top","pallet","W",PINE,(-540,540),(130,144),(-340,340),role="texture",views="p")
    turned(k,"casing","W",SHEET,((0,300),(1600,300)))
    turned(k,"top-cover","K",COVER,((1600,300),(1690,300),(1750,240)),front=299,role="texture")
    coin(k,"flange-mouth","tank","K",IRON,(285,360),300,0,90,role="texture")
    belt(k,306,246,870,970)
    for name,s in (("l",1),("r",-1)):
        z=lambda a,b:(a,b) if s>0 else (-b,-a)
        beam(k,"truck-rail-"+name,"K",STEEL,"y",(-1055,-980),(8,1188),z(130,205),role="texture")
        rod(k,"wheel-"+name,"truck","K",TYRE,-1020,108,z(205,280),108,role="texture")
    beam(k,"truck-bar","K",STEEL,"z",(-1055,-980),(1113,1188),(-130,130),role="texture")
    beam(k,"truck-toe","K",STEEL,"z",(-1055,-980),(8,83),(-130,130),role="texture")
def figure(k,s):
    {"50":fifty,"100":hundred,"200":two_hundred,"500":sign}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)

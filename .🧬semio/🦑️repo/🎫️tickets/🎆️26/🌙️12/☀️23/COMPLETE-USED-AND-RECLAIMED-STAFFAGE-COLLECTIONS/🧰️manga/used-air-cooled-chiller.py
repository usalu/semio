"""❄️ A decommissioned air-cooled scroll chiller rests on two timbers: black rails with lifting holes, a white casing with its service bay open on two white compressor shells, a toned ribbed V of coils and a thin white deck with two fan cowls; the removed panel lies on the floor below."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-air-cooled-chiller"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["bearer-softwood","galvanised-steel","powder-coat-faded","aluminium-fins","coated-wire","painted-steel","copper-oxidised","elastomer-foam","steel-pipe","pe-cap","rubber-cable"]
NOTES=text("A decommissioned air-cooled scroll chiller rests on two timbers: black rails with lifting holes, a white casing with its service bay open on two white compressor shells, a toned ribbed V of coils and a thin white deck with two fan cowls; the removed panel lies on the floor below.","Ein ausgebauter luftgekühlter Scroll-Kaltwassersatz ruht auf zwei Kanthölzern: schwarze Grundholme mit Hebeösen, weißes Gehäuse mit offenem Wartungsfach und zwei weißen Verdichtern, getöntes geripptes Register-V und dünnes weißes Deck mit zwei Ventilatordüsen; die abgenommene Blende liegt darunter am Boden.")
DECISIONS=bilingual_decisions([["Toned bearers; black isolator plates with white springs and two black turns; black rails with two white lifting holes; white casing with a dark far side and a toned type plate; open bay with dark back wall, two white round-shouldered shells on black feet with black terminal boxes and a white header, black evaporator; toned coils with thirteen black ribs, seven black guard wires and a ragged black dent of five bent slivers on the right coil; toned service end panel, white rear one; white deck with two open cowls, dark wells, five white blades, black hub, motor, eight spokes and one hoop each; white stubs with black caps, black cut cable; toned panel on the floor.","Getönte Lagerhölzer; schwarze Isolatorplatten mit weißen Federn und zwei schwarzen Windungen; schwarze Holme mit zwei weißen Hebeösen; weißes Gehäuse mit dunkler abgewandter Seite und getöntem Typenschild; offenes Fach mit dunkler Rückwand, zwei weißen rundschultrigen Verdichtern auf schwarzen Füßen mit schwarzen Klemmkästen und weißem Sammler, schwarzer Verdampfer; getönte Register mit dreizehn schwarzen Rippen, sieben schwarzen Schutzdrähten und schwarzer ausgefranster Delle aus fünf verbogenen Splittern am rechten Register; getönte Stirnwand der Wartungsseite, weiße hintere; weißes Deck mit zwei offenen Düsen, dunklen Schächten, je fünf weißen Schaufeln, schwarzer Nabe, Motor, acht Speichen und einem Reif; weiße Stutzen mit schwarzen Kappen, schwarzes gekapptes Kabel; getönte Blende am Boden."],["Toned bearers, black isolator blocks, black rails with lifting holes; white casing with dark far side; open bay with dark back wall, two white shells and the black evaporator; toned coils with seven ribs, three wires and one ragged black dent; open cowls with dark wells, five white blades, black motor and four spokes; black stubs and cable; toned panel.","Getönte Lagerhölzer, schwarze Isolatorblöcke, schwarze Holme mit Hebeösen; weißes Gehäuse mit dunkler abgewandter Seite; offenes Fach mit dunkler Rückwand, zwei weißen Verdichtern und schwarzem Verdampfer; getönte Register mit sieben Rippen, drei Drähten und einer ausgefransten schwarzen Delle; offene Düsen mit dunklen Schächten, fünf weißen Schaufeln, schwarzem Motor und vier Speichen; schwarze Stutzen und Kabel; getönte Blende."],["White bearers, black isolator blocks and base frame; white casing; open bay as a shell with black back wall, two white shells and the dark evaporator; coils as the one tone with four black ribs; black deck edge under a white top, two open cowl rings with black floors; black stubs; white panel.","Weiße Lagerhölzer, schwarze Isolatorblöcke und Grundrahmen; weißes Gehäuse; offenes Fach als Schale mit schwarzer Rückwand, zwei weißen Verdichtern und dunklem Verdampfer; Register als der eine Ton mit vier schwarzen Rippen; schwarze Deckkante unter weißer Oberseite, zwei offene Düsenringe mit schwarzen Böden; schwarze Stutzen; weiße Blende."],["A sign: black bearers, isolator blocks and base band, white casing with the open bay as a black window, the V as the one toned funnel, white deck with two white drums and black openings, one black stub block, the panel as a white slab on the floor that closes the window when it is put back.","Ein Zeichen: schwarze Lagerhölzer, Isolatorblöcke und Sockelband, weißes Gehäuse mit dem offenen Fach als schwarzem Fenster, das V als der eine getönte Trichter, weißes Deck mit zwei weißen Trommeln und schwarzen Öffnungen, ein schwarzer Stutzenblock, die Blende als weiße Platte am Boden, die wieder eingesetzt das Fenster schließt."]],["True length, width and height; rails, casing, V, deck and cowls keep their storeys; guard wires are widened to the pen, the panel is 80 mm thick at 1:500.","Wahre Länge, Breite und Höhe; Holme, Gehäuse, V, Deck und Düsen behalten ihre Geschosse; Schutzdrähte sind auf Federbreite verstärkt, die Blende ist bei 1:500 80 mm dick."],["Receiver, switchgear and piping behind the closed casing, fin pitch, screws, labels; coarser scales drop type plate, header, feet, terminal boxes, hoops, wires, cable and impellers step by step.","Sammler, Schaltgerät und Rohre hinter dem geschlossenen Gehäuse, Lamellenteilung, Schrauben, Schilder; gröbere Maßstäbe lassen Typenschild, Sammler, Füße, Klemmkästen, Reife, Drähte, Kabel und Laufräder schrittweise weg."])
VOLUME_DECISIONS=DECISIONS
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body",views="efp",front=None):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right: the smallest z lies on top; `views` leaves hidden views out."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    order=(reach(2,-1),reach(0,1) if front is None else front,reach(1,1))
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=tuple(o if v in views else None for o,v in zip(order,"efp")),material=material,role=role)
def stroke(k,id,bone,ink,material,ends,side=1,role="texture"):
    """🖌️ As the library stroke, with the same true depth for the side elevation."""
    rows=[tuple(float(v)/1000 for v in sample.split(",")) for sample in ends.split()]
    a,b=[(x,y+k.lift[1],z*side) for x,y,z,r in rows]
    r,t=rows[0][3],rows[1][3]
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=(max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t)),material=material,role=role)
def panel(k,ink,thick):
    """🚪️ The loose end panel as one flat body along its height, so that every view follows it when it is turned up onto the service end; it is painted over the bay and under the front bearer."""
    profile(k,"service-panel","service-panel",ink,"x",M[2],f"-310,{thick/2},0,{thick/2},460 310,{thick/2},0,{thick/2},460",exp=12,front=1.001)
def clockwise(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def slab(k,id,bone,ink,slot,x,y,z,role="body",views="efp",front=None):
    """🧱️ One sharp box from its three spans in millimetres, with its rectangle in every view it is seen in."""
    (x0,x1),(y0,y1),(z0,z1)=[(v[0]/1000,v[1]/1000) for v in (x,y,z)]
    k.box(id,bone,SWATCH[ink],((x0+x1)/2,(y0+y1)/2,(z0+z1)/2),(x1-x0,y1-y0,z1-z0),material=M[slot],role=role)
    if "e" in views:
        k.el(id,bone,P([(x0,y0),(x1,y0),(x1,y1),(x0,y1)]),SWATCH[ink],role=role,z=-z0)
    if "f" in views:
        k.fr(id,bone,P([(z0,y0),(z1,y0),(z1,y1),(z0,y1)]),SWATCH[ink],role=role,z=x1 if front is None else front)
    if "p" in views:
        k.pl(id,bone,P([(x0,z0),(x1,z0),(x1,z1),(x0,z1)]),SWATCH[ink],role=role,z=y1)
def prism(k,id,bone,ink,slot,outline,x,role="body",views="efp",depth=None):
    """🔺️ A section `(y, z)` in millimetres standing across the unit between two x: one extrusion."""
    pts=[(y/1000,z/1000) for y,z in outline]
    x0,x1=x[0]/1000,x[1]/1000
    ys,zs=[p[0] for p in pts],[p[1] for p in pts]
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],"front",clockwise(pts),x0,x1,material=M[slot],role=role)
    if "e" in views:
        k.el(id,bone,P([(x0,min(ys)),(x1,min(ys)),(x1,max(ys)),(x0,max(ys))]),SWATCH[ink],role=role,z=-min(zs) if depth is None else depth)
    if "f" in views:
        k.fr(id,bone,P([(z,y) for y,z in pts]),SWATCH[ink],role=role,z=x1)
    if "p" in views:
        k.pl(id,bone,P([(x0,min(zs)),(x1,min(zs)),(x1,max(zs)),(x0,max(zs))]),SWATCH[ink],role=role,z=max(ys))
def circle(cx,r,count=32):
    return [(r*math.sin(math.tau*i/count)/1000,(cx+r*math.cos(math.tau*i/count))/1000) for i in range(count)]
def deck(k,id,ink,y,holes=()):
    """🕳️ The fan deck lying over the V between two heights, with its round openings in the body."""
    y0,y1=y[0]/1000,y[1]/1000
    if k.m:
        k.m.ext(id,"unit",SWATCH[ink],"top",clockwise([(-0.5,-1.0),(0.5,-1.0),(0.5,1.0),(-0.5,1.0)]),y0,y1,material=M[2],**({"holes":[clockwise(circle(cx,370)) for cx in holes]} if holes else {}))
    k.el(id,"unit",P([(-1.0,y0),(1.0,y0),(1.0,y1),(-1.0,y1)]),SWATCH[ink],z=0.5)
    k.fr(id,"unit",P([(-0.5,y0),(0.5,y0),(0.5,y1),(-0.5,y1)]),SWATCH[ink],z=1.0)
    k.pl(id,"unit",P([(-1.0,-0.5),(1.0,-0.5),(1.0,0.5),(-1.0,0.5)]),SWATCH[ink],z=y1)
def cowl(k,name,cx,floor,depth,front=True):
    """🥁️ One shallow fan cowl as an open ring on the deck with the floor of its well: rim, inside and floor."""
    c=cx/1000
    if k.m:
        k.m.ext(f"cowl-{name}","unit","white","top",clockwise(circle(cx,400)),1.72,1.84,material=M[2],holes=[clockwise(circle(cx,370))])
        k.m.ext(f"well-{name}","unit",SWATCH[floor],"top",clockwise(circle(cx,368)),depth[0]/1000,depth[1]/1000,material=M[2],role="texture")
    k.el(f"cowl-{name}","unit",P([(c-0.4,1.72),(c+0.4,1.72),(c+0.4,1.84),(c-0.4,1.84)]),"white",z=0.4)
    if front:
        k.fr(f"cowl-{name}","unit",P([(-0.4,1.72),(0.4,1.72),(0.4,1.84),(-0.4,1.84)]),"white",z=c+0.4)
    k.pl(f"cowl-{name}","unit",E(c,0,0.4,0.4),"white",z=1.7202)
    k.pl(f"well-{name}","unit",E(c,0,0.37,0.37),SWATCH[floor],role="texture",z=1.7204)
def rail(k,id,z,holes):
    """🛤️ One base rail between two z, with its round lifting holes through the body."""
    rings=[[(x+0.025*math.cos(math.tau*i/24),0.21+0.025*math.sin(math.tau*i/24)) for i in range(24)] for x in (-0.75,0.75)] if holes else []
    z0,z1=z[0]/1000,z[1]/1000
    if k.m:
        k.m.ext(id,"unit","black","side",clockwise([(-1.0,0.14),(1.0,0.14),(1.0,0.28),(-1.0,0.28)]),z0,z1,material=M[1],**({"holes":[clockwise(r) for r in rings]} if holes else {}))
    k.fr(id,"unit",P([(z0,0.14),(z1,0.14),(z1,0.28),(z0,0.28)]),"black",z=1.0)
    if z0<0:
        k.el(id,"unit",P([(-1.0,0.14),(1.0,0.14),(1.0,0.28),(-1.0,0.28)]),"black",z=-z0)
        for n,x in enumerate((-0.75,0.75) if holes else ()):
            k.el(f"{id}-hole-{n+1}","unit",E(x,0.21,0.025,0.025),"white",role="texture",z=-z0+0.0005)
def slope(t,sign,proud=0):
    return (940+740*t,sign*(210+280*t+proud))
def coil(k,name,sign,ink,ribs,width,wires,proud):
    """🌬️ One inclined coil of the V with its black fin ribs and guard wires lying proud on the outer face."""
    see="e" if sign<0 else ""
    prism(k,f"coil-{name}","unit",ink,3,[(940,sign*210),(1680,sign*490),(1680,sign*385),(940,sign*105)],(-920,920),views=see+"f")
    for n,x in enumerate(ribs):
        prism(k,f"rib-{name}-{n+1}","unit","K",3,[slope(0,sign),slope(1,sign),slope(1,sign,proud),slope(0,sign,proud)],(x-width/2,x+width/2),role="texture",views=see)
    for n,t in enumerate(wires):
        y,z=slope(t,sign)
        prism(k,f"wire-{name}-{n+1}","unit","K",4,[(y-width/2,z),(y+width/2,z),(y+width/2,z+sign*(proud+4)),(y-width/2,z+sign*(proud+4))],(-920,920),role="texture",views=see,depth=0.49+(proud+4)/1000)
def dent(k,radius,sunk,slivers):
    """💥️ The crushed fins: bent slivers `(x, lower tip, middle, upper tip)` along the slope, each black and tapered to both ends."""
    for n,(x,low,mid,high) in enumerate(slivers):
        for end,tip in (("down",low),("up",high)):
            (y0,z0),(y1,z1)=slope(mid,-1,-sunk),slope(tip,-1)
            k.cone(f"dented-fins-{n+1}-{end}","unit","black",(x/1000,y0/1000+k.lift[1],z0/1000),((x+(18 if end=="up" else -12))/1000,y1/1000+k.lift[1],z1/1000),radius/1000,0.0,z=(0.502+n*0.0001,None,None),material=M[3],role="texture")
def blade(k,id,bone,cx,turn):
    """🌀️ One pointed sheet blade of an impeller, lying flat under the guard."""
    pts=[(r*math.sin(math.radians(turn+a))/1000,(cx+r*math.cos(math.radians(turn+a)))/1000) for r,a in ((75,-30),(325,-12),(345,8),(325,24),(75,30))]
    if k.m:
        k.m.ext(id,bone,"white","top",clockwise(pts),1.712,1.716,material=M[5],role="texture")
    k.pl(id,bone,P([(x,z) for z,x in pts]),"white",role="texture",z=1.73)
def fans(k,spokes,radius,hoop):
    for name,cx in (("front",500),("rear",-500)):
        cowl(k,name,cx,"D",(1600,1606),front=name=="front")
        for n,turn in enumerate((14,86,158,230,302)):
            blade(k,f"fan-{name}-blade-{n+1}",f"fan-{name}",cx,turn)
        profile(k,f"fan-{name}-hub","fan-"+name,"K","y",M[5],f"{cx},1690,0,70,70 {cx},1740,0,70,70",exp=2,views="p")
        profile(k,f"motor-{name}","unit","K","y",M[5],f"{cx},1740,0,90,90 {cx},1832,0,90,90",exp=2,views="p")
        for n in range(spokes):
            a=math.tau*n/spokes+0.2
            stroke(k,f"guard-spoke-{name}-{n+1}","unit","K",M[4],f"{cx+88*math.cos(a):.1f},{1839-radius},{88*math.sin(a):.1f},{radius} {cx+366*math.cos(a):.1f},{1839-radius},{366*math.sin(a):.1f},{radius*0.6:.1f}")
        for n in range(8 if hoop else 0):
            a,b=math.tau*n/8+0.2,math.tau*(n+1)/8+0.2
            stroke(k,f"guard-hoop-{name}-{n+1}","unit","K",M[4],f"{cx+230*math.cos(a):.1f},1834,{230*math.sin(a):.1f},4 {cx+230*math.cos(b):.1f},1834,{230*math.sin(b):.1f},4")
def shells(k,shoulder=True):
    for n,z in enumerate((-300,-20)):
        profile(k,f"compressor-{n+1}","unit","W","y",M[5],f"720,340,{z},120,120 720,800,{z},120,120",exp=2,views="f")
        if shoulder:
            profile(k,f"compressor-{n+1}-shoulder","unit","W","y",M[5],f"720,800,{z},120,120 720,880,{z},50,50",exp=2,views="f")
def bay(k,fine):
    slab(k,"rear-casing","unit","W",2,(-1000,400),(280,940),(-500,500),views="ep")
    slab(k,"bay-floor","unit","K",1,(400,1000),(280,300),(-500,500),views="ef")
    slab(k,"bay-roof","unit","W",2,(400,1000),(920,940),(-500,500),views="ef")
    slab(k,"bay-wall-r","unit","W",2,(400,1000),(300,920),(-500,-480 if fine else -440),views="ef")
    slab(k,"bay-wall-l","unit","W",2,(400,1000),(300,920),(480 if fine else 440,500),views="f")
    if fine:
        slab(k,"bay-post-r","unit","W",2,(960,1000),(300,920),(-480,-440),views="f")
        slab(k,"bay-post-l","unit","W",2,(960,1000),(300,920),(440,480),views="f")
    slab(k,"bay-back","unit","D",2,(400,404),(300,920),(-480,480),role="texture",views="f")
    slab(k,"casing-shade","unit","D",2,(-1000,1000),(280,940),(500,505),role="texture",views="f")
def fine(k,s):
    first=s=="50"
    slab(k,"bearer-rear","bearers","L",0,(-670,-530),(0,140),(-600,600),views="ep")
    slab(k,"bearer-front","bearers","L",0,(530,670),(0,140),(-600,600),front=1.002)
    panel(k,"L",25)
    for end,x in (("rear",-850),("front",850)):
        for side,z in (("r",-470),("l",470)):
            see=("e" if z<0 else "")+("f" if x>0 else "")
            if first:
                slab(k,f"iso-plate-{end}-{side}","isolators","K",1,(x-80,x+80),(20,30),(z-50,z+50),views=see,front=1.003)
                profile(k,f"iso-spring-{end}-{side}","isolators","W","y",M[5],f"{x},30,{z},35,35 {x},115,{z},35,35",exp=2,views=see,front=1.003)
                for n,y in enumerate((52,86)):
                    profile(k,f"iso-turn-{end}-{side}-{n+1}","isolators","K","y",M[5],f"{x},{y},{z},37,37 {x},{y+9},{z},37,37",exp=2,role="texture",views=see,front=1.004)
                slab(k,f"iso-cap-{end}-{side}","isolators","K",1,(x-60,x+60),(115,140),(z-50,z+50),views=see,front=1.003)
            else:
                slab(k,f"iso-block-{end}-{side}","isolators","K",5,(x-50,x+50),(20,140),(z-50,z+50),views=see,front=1.003)
    rail(k,"rail-r",(-500,-440),True)
    rail(k,"rail-l",(440,500),True)
    slab(k,"cross-rail-rear","unit","K",1,(-1000,-940),(140,280),(-440,440),views="")
    slab(k,"cross-rail-front","unit","K",1,(940,1000),(140,280),(-440,440),views="f")
    bay(k,first)
    shells(k)
    slab(k,"evaporator","unit","K",7,(620,810),(300,900),(140,420),views="f")
    if first:
        for n,z in enumerate((-300,-20)):
            slab(k,f"comp-feet-{n+1}","unit","K",5,(600,840),(300,340),(z-120,z+120),views="f")
            slab(k,f"terminal-box-{n+1}","unit","K",5,(830,900),(550,650),(z-50,z+50),views="f")
        profile(k,"suction-header","unit","W","z",M[6],"855,760,-300,17,17 855,760,-20,17,17",exp=2,views="f")
        slab(k,"type-plate","unit","L",3,(-300,-140),(700,800),(-503,-500),role="texture",views="e")
    ribs,width,wires,proud=(tuple(range(-780,781,130)),10,tuple(n/8 for n in range(1,8)),3) if first else ((-780,-520,-260,0,260,520,780),20,(0.25,0.5,0.75),5)
    coil(k,"r",-1,"L",ribs,width,wires,proud)
    coil(k,"l",1,"L",ribs,width,wires,proud)
    if first:
        dent(k,30,16,((292,0.40,0.50,0.57),(340,0.34,0.47,0.63),(390,0.37,0.49,0.60),(440,0.31,0.45,0.62),(490,0.39,0.46,0.54)))
    else:
        dent(k,38,20,((300,0.36,0.49,0.62),(370,0.28,0.47,0.66),(440,0.34,0.45,0.60)))
    prism(k,"end-panel-rear","unit","W",2,[(940,-210),(1680,-490),(1680,490),(940,210)],(-980,-920),views="e")
    prism(k,"end-panel-front","unit","L",2,[(940,-210),(1680,-490),(1680,490),(940,210)],(920,980),views="ef")
    deck(k,"fan-deck","W",(1680,1720),holes=(500,-500))
    fans(k,8 if first else 4,5 if first else 10,first)
    if first:
        for name,y in (("supply",450),("return",750)):
            profile(k,f"water-stub-{name}","unit","W","x",M[8],f"-1080,{y},300,30,30 -1000,{y},300,30,30",exp=2,views="ep")
            profile(k,f"stub-cap-{name}","unit","K","x",M[9],f"-1100,{y},300,36,36 -1080,{y},300,36,36",exp=2,views="ep")
    else:
        for name,y in (("supply",450),("return",750)):
            profile(k,f"water-stub-{name}","unit","K","x",M[8],f"-1100,{y},300,30,30 -1000,{y},300,30,30",exp=2,views="ep")
    profile(k,"cable-stub","unit","K","x",M[10],"-1100,600,-300,16,16 -1000,600,-300,16,16",exp=2,views="ep")
def coarse(k):
    slab(k,"bearer-rear","bearers","W",0,(-670,-530),(0,140),(-600,600),views="ep")
    slab(k,"bearer-front","bearers","W",0,(530,670),(0,140),(-600,600),front=1.002)
    panel(k,"W",25)
    for end,x in (("rear",-850),("front",850)):
        for side,z in (("r",-450),("l",450)):
            slab(k,f"iso-block-{end}-{side}","isolators","K",5,(x-50,x+50),(20,140),(z-50,z+50),views=("e" if z<0 else "")+("f" if x>0 else ""),front=1.003)
    slab(k,"base-frame","unit","K",1,(-1000,1000),(140,280),(-500,500),views="ef")
    slab(k,"rear-casing","unit","W",2,(-1000,400),(280,940),(-500,500),views="e")
    slab(k,"bay-roof","unit","W",2,(400,1000),(850,940),(-500,500),views="ef")
    slab(k,"bay-wall-r","unit","W",2,(400,1000),(280,850),(-500,-410),views="ef")
    slab(k,"bay-wall-l","unit","W",2,(400,1000),(280,850),(410,500),views="f")
    slab(k,"bay-back","unit","K",2,(400,410),(280,850),(-410,410),role="texture",views="f")
    for n,z in enumerate((-270,-10)):
        profile(k,f"compressor-{n+1}","unit","W","y",M[5],f"720,280,{z},120,120 720,800,{z},120,120",exp=2,views="f")
    slab(k,"evaporator","unit","D",7,(620,810),(280,800),(150,390),views="f")
    for name,sign in (("r",-1),("l",1)):
        see="e" if sign<0 else ""
        prism(k,f"coil-{name}","unit","L",3,[(940,sign*210),(1680,sign*490),(1680,sign*385),(940,sign*105)],(-920,920),views=see)
        for n,x in enumerate((-690,-230,230,690)):
            prism(k,f"rib-{name}-{n+1}","unit","K",3,[slope(0,sign),slope(1,sign),slope(1,sign,10),slope(0,sign,10)],(x-20,x+20),role="texture",views=see)
    prism(k,"end-panel-rear","unit","W",2,[(940,-210),(1680,-490),(1680,490),(940,210)],(-980,-920),views="e")
    prism(k,"end-panel-front","unit","L",2,[(940,-210),(1680,-490),(1680,490),(940,210)],(920,980),views="ef")
    deck(k,"fan-deck","K",(1680,1710))
    slab(k,"fan-deck-top","unit","W",2,(-1000,1000),(1710,1720),(-500,500),views="p")
    cowl(k,"front",500,"K",(1720,1750))
    cowl(k,"rear",-500,"K",(1720,1750),front=False)
    for name,y in (("supply",450),("return",750)):
        profile(k,f"water-stub-{name}","unit","K","x",M[8],f"-1100,{y},300,30,30 -1000,{y},300,30,30",exp=2,views="ep")
def sign(k):
    slab(k,"bearer-rear","bearers","K",0,(-670,-530),(0,140),(-600,600),views="ep")
    slab(k,"bearer-front","bearers","K",0,(530,670),(0,140),(-600,600),front=1.002)
    panel(k,"W",80)
    for end,x in (("rear",-850),("front",850)):
        for side,z in (("r",-450),("l",450)):
            slab(k,f"iso-block-{end}-{side}","isolators","K",5,(x-50,x+50),(20,140),(z-50,z+50),views=("e" if z<0 else "")+("f" if x>0 else ""),front=1.003)
    slab(k,"base-frame","unit","K",1,(-1000,1000),(140,280),(-500,500),views="ef")
    slab(k,"lower-block","unit","W",2,(-1000,980),(280,940),(-500,500),views="ef")
    slab(k,"bay","unit","K",2,(980,1000),(370,860),(-420,420),views="ef")
    prism(k,"top-prism","unit","L",3,[(940,-210),(1680,-490),(1680,490),(940,210)],(-980,980),views="ef")
    slab(k,"fan-deck","unit","W",2,(-1000,1000),(1680,1720),(-500,500))
    for name,cx in (("front",500),("rear",-500)):
        profile(k,f"fan-drum-{name}","unit","W","y",M[2],f"{cx},1720,0,400,400 {cx},1815,0,400,400",exp=2,views="efp" if cx>0 else "ep")
        profile(k,f"fan-opening-{name}","unit","K","y",M[4],f"{cx},1815,0,310,310 {cx},1840,0,310,310",exp=2,views="efp" if cx>0 else "ep")
    slab(k,"water-stub-block","unit","K",8,(-1100,-1000),(400,800),(250,350),views="ep")
def figure(k,s):
    if s in ("50","100"):
        fine(k,s)
    elif s=="200":
        coarse(k)
    else:
        sign(k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)

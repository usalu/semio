"""🌬️ Three used rectangular ducts lie flange on flange on a pallet, white sheet over a black lining and open from end to end, with a bend that shows its white guide vanes, a reducer, a riveted patch, black sealant remnants and the rods of two trapeze hangers standing beside the stack."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-rectangular-duct-stack"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["galvanised-steel","zinc-plated-steel","softwood","sealant"]
NOTES=text("Three used rectangular ducts lie flange on flange on a pallet, white sheet over a black lining and open from end to end, with a bend that shows its white guide vanes, a reducer, a riveted patch, black sealant remnants and the rods of two trapeze hangers standing beside the stack.","Drei gebrauchte Rechteckkanäle liegen Flansch auf Flansch auf einer Palette, weißes Blech über schwarzer Auskleidung und von Ende zu Ende offen, dazu ein Bogen mit weißen Leitblechen, ein Übergangsstück, ein aufgenieteter Flicken, schwarze Dichtmassenreste und die Stangen zweier Trapezabhängungen neben dem Stapel.")
DECISIONS=bilingual_decisions([["Hollow white ducts with a black lining on a toned floor, white 30 mm flange frames with black corner pieces and black sealant remnants; crossed pen strokes for the cross-breaking, a toned dust wedge low on each side, a toned patch with six rivets, a toned label ghost; the bend with three white vane edges, the middle one bent wide, a toned zone and three arcs on its cheek; hard black shadows of bend and reducer on the top duct; every pallet board.","Hohle weiße Kanäle mit schwarzer Auskleidung auf getöntem Boden, weiße 30-mm-Flanschrahmen mit schwarzen Ecken und schwarzen Dichtmassenresten; gekreuzte Federstriche für die Kreuzkantung, ein getönter Staubkeil unten an jeder Seite, ein getönter Flicken mit sechs Nieten, ein getönter Etikettrest; der Bogen mit drei weißen Leitblechkanten, die mittlere breit verbogen, einer getönten Zone und drei Bögen auf der Wange; harte schwarze Schatten von Bogen und Übergangsstück auf dem obersten Kanal; jedes Palettenbrett."],["Hollow ducts with 40 mm white frames, black corners and three sealant strips; crossed strokes, dust wedge and patch without rivets; three vane edges, two arcs on the cheek; pallet with one deck slab.","Hohle Kanäle mit weißen 40-mm-Rahmen, schwarzen Ecken und drei Dichtmassestreifen; gekreuzte Striche, Staubkeil und Flicken ohne Niete; drei Leitblechkanten, zwei Bögen auf der Wange; Palette mit einer Deckplatte."],["Hollow ducts with 50 mm white frames, one diagonal stroke on the lowest and the top duct and on the reducer; patch, far sides and bend throat carry the one tone; only the bent vane stays as a white edge in the black mouth of the bend; white pallet deck on nine black legs.","Hohle Kanäle mit weißen 50-mm-Rahmen, je ein Diagonalstrich auf dem untersten und dem obersten Kanal und auf dem Übergangsstück; Flicken, abgewandte Seiten und Bogenkehle tragen den einen Ton; nur das verbogene Leitblech bleibt als weiße Kante in der schwarzen Bogenmündung; weiße Palettenplatte auf neun schwarzen Füßen."],["A sign: three white ducts open from end to end on a black pallet, the quarter ring of the bend and the trapezoid of the reducer on top with one black shadow, two pairs of thin rods.","Ein Zeichen: drei weiße, durchgehend offene Kanäle auf einer schwarzen Palette, darauf der Viertelring des Bogens und das Trapez des Übergangsstücks mit einem schwarzen Schatten, zwei Paar dünne Stangen."]],["True lengths, heights, radii and rod diameter; the flange frames grow from 30 to 40, 50 and 75 mm so that the white rim survives the pen, and the sheet is 6 to 75 mm thick. Every straight duct and the reducer are open from end to end: the front elevation draws frame, sheet and lining as rings round the free opening, and only the bend, whose outer wall closes the view, keeps a black mouth.","Wahre Längen, Höhen, Radien und Stangendurchmesser; die Flanschrahmen wachsen von 30 auf 40, 50 und 75 mm, damit der weiße Rand neben der Feder bleibt, und das Blech ist 6 bis 75 mm dick. Jeder gerade Kanal und das Übergangsstück sind von Ende zu Ende offen: die Vorderansicht zeichnet Rahmen, Blech und Auskleidung als Ringe um die freie Öffnung, und nur der Bogen, dessen Außenwand den Blick schließt, behält eine schwarze Mündung."],["Lock seams, bolt holes, channel lips of the rails, wood grain; from 1:100 on rivets, nuts and label ghost; from 1:200 on sealant, corner pieces and dust; at 1:500 patch, vanes and strokes.","Falze, Schraubenlöcher, Lippen der Schienen, Holzmaserung; ab 1:100 Niete, Muttern und Etikettrest; ab 1:200 Dichtmasse, Ecken und Staub; bei 1:500 Flicken, Leitbleche und Striche."])
VOLUME_DECISIONS=DECISIONS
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
def clockwise(points):
    """🔁 The ring in the turning sense the body builder expects."""
    area=sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def metres(points):
    return [(a/1000,b/1000) for a,b in points]
def rect(a,b):
    return [(a[0],b[0]),(a[1],b[0]),(a[1],b[1]),(a[0],b[1])]
def flat(k,view,id,bone,ink,points,depth,role="body"):
    """📄 One polygon in millimetres on the sheet of one view."""
    getattr(k,view)(id,bone,P(metres(points)),SWATCH[ink],role=role,z=depth/1000)
def solid(k,id,bone,ink,slot,plane,points,start,end,hole=None,role="body"):
    """🔪 One extrusion in millimetres, in the body only: `side` (x, y), `front` (y, z), `top` (z, x)."""
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],plane,clockwise(metres(points)),start/1000,end/1000,material=M[slot],role=role,**({"holes":[clockwise(metres(hole))]} if hole else {}))
def slab(k,id,bone,ink,slot,x,y,z,role="body"):
    """🧱️ One sharp box from its three spans, with its rectangle in every view."""
    k.box(id,bone,SWATCH[ink],tuple(sum(v)/2000 for v in (x,y,z)),tuple((v[1]-v[0])/1000 for v in (x,y,z)),material=M[slot],role=role)
    flat(k,"el",id,bone,ink,rect(x,y),-z[0],role)
    flat(k,"fr",id,bone,ink,rect(z,y),x[1],role)
    flat(k,"pl",id,bone,ink,rect(x,z),y[1],role)
def ring(k,id,bone,ink,y,z,hole_y,hole_z,depth,role="body"):
    """🕳️ One open ring in millimetres on the front sheet: the paper stays free inside it."""
    if k.a:
        to=k.a.local(bone,"front")
        loops=[rect(z,y),rect(hole_z,hole_y)[::-1]]
        d=" ".join("M "+" L ".join(" ".join(f"{v:.4f}".rstrip("0").rstrip(".") or "0" for v in to(a/1000,b/1000)) for a,b in loop)+" Z" for loop in loops)
        if any(shape["id"]==id for shape in k.a.views["front"]):
            raise SystemExit(f"duplicate shape id {id} in front")
        k.a.views["front"].append({"kind":"path","id":id,"bone":bone,"role":role,"z":depth/1000,"filled":True,"tone":{"W":1.0,"K":0.04,"L":0.8,"D":0.5}[ink],"swatch":SWATCH[ink],"d":d})
def sheet(k,id,bone,ink,slot,points,y,el=None,fr=None,role="body"):
    """📃 One lying plate from its outline in plan (x, z), with its thin edge in both elevations."""
    xs,zs=[p[0] for p in points],[p[1] for p in points]
    solid(k,id,bone,ink,slot,"top",[(b,a) for a,b in points],*y,role=role)
    flat(k,"el",id,bone,ink,rect((min(xs),max(xs)),y),-min(zs) if el is None else el,role)
    flat(k,"fr",id,bone,ink,rect((min(zs),max(zs)),y),max(xs) if fr is None else fr,role)
    flat(k,"pl",id,bone,ink,points,y[1],role)
def mark(k,id,bone,ink,slot,axis,sections):
    """✒️ One flat mark without key line."""
    profile(k,id,bone,ink,axis,M[slot],sections,exp=12,role="texture")
def arc(r,steps,far=(1464,-294)):
    """↩️ A line of the bend at radius r about (1420, -250) with both straight collars, from the side mouth to the front mouth."""
    turn=[(1420-r*math.cos(math.radians(90*i/steps)),-250+r*math.sin(math.radians(90*i/steps))) for i in range(steps+1)]
    return [(1420-r,far[1])]+turn+[(far[0],-250+r)]
def strip(a,b,steps,far=(1464,-294)):
    return arc(a,steps,far)+arc(b,steps,far)[::-1]
def sliver(r,start,end,peak,steps=10):
    """🌙 A curved pen stroke on the cheek, thick in the middle and pointed at both ends."""
    def at(t,offset):
        w=math.radians(start+(end-start)*t)
        return (1420-(r+offset)*math.cos(w),-250+(r+offset)*math.sin(w))
    out=[at(i/steps,peak/2*math.sin(math.pi*i/steps)) for i in range(steps+1)]
    return out+[at(i/steps,-peak/2*math.sin(math.pi*i/steps)) for i in range(steps-1,0,-1)]
def corners(k,id,bone,x,y,z,leg):
    """📐 Four black corner pieces on the face of a flange frame that looks along the run."""
    for name,b,c,up,out in (("low-right",y[0],z[0],1,1),("low-left",y[0],z[1],1,-1),("high-right",y[1],z[0],-1,1),("high-left",y[1],z[1],-1,-1)):
        points=[(b,c),(b+up*leg,c),(b,c+out*leg)]
        solid(k,f"{id}-{name}",bone,"K",0,"front",points,*x,role="texture")
        if x[1]>1400:
            flat(k,"fr",f"{id}-{name}",bone,"K",[(p[1],p[0]) for p in points],x[1],"texture")
def frame(k,id,bone,x,y,z,hole_y,hole_z,mouth=False):
    """🔲 One standing flange frame across the run, an open ring from ahead; only a mouth that a wall closes behind it shows black."""
    solid(k,id,bone,"W",0,"front",rect(y,z),*x,hole=rect(hole_y,hole_z))
    flat(k,"el",id,bone,"W",rect(x,y),-z[0])
    flat(k,"pl",id,bone,"W",rect(x,z),y[1])
    ring(k,id,bone,"W",y,z,hole_y,hole_z,x[1])
    if mouth:
        flat(k,"fr",f"{id}-mouth",bone,"K",rect(hole_z,hole_y),x[1]+.2,"texture")
def duct(k,name,base,depth,bar,wall,skin):
    """🌬️ One straight section: a tube of white sheet over a black skin, open from end to end, with a frame at each end; from ahead sheet and skin are rings round the free opening."""
    y,bone=(base,base+300),name
    hole=((base+wall,base+300-wall),(-300+wall,300-wall))
    inner=((base+wall+skin,base+300-wall-skin),(-300+wall+skin,300-wall-skin))
    solid(k,f"{name}-tube",bone,"W",0,"front",rect(y,(-300,300)),depth,1500-depth,hole=rect(*hole))
    solid(k,f"{name}-skin",bone,"K",0,"front",rect((hole[0][0]-1,hole[0][1]+1),(hole[1][0]-1,hole[1][1]+1)),2,1498,hole=rect(*inner),role="texture")
    solid(k,f"{name}-floor",bone,"L",0,"front",rect((inner[0][0],inner[0][0]+skin/2),inner[1]),2,1498,role="texture")
    ring(k,f"{name}-tube",bone,"W",y,(-300,300),*hole,1500-depth)
    ring(k,f"{name}-skin",bone,"K",*hole,*inner,1498,"texture")
    flat(k,"fr",f"{name}-floor",bone,"L",rect(inner[1],(inner[0][0],inner[0][0]+skin/2)),1498.2,"texture")
    flat(k,"el",f"{name}-tube",bone,"W",rect((depth,1500-depth),y),300)
    flat(k,"pl",f"{name}-tube",bone,"W",rect((depth,1500-depth),(-300,300)),base+300)
    outline=((base-30,base+330),(-330,330))
    opening=((base-30+bar,base+330-bar),(-330+bar,330-bar))
    frame(k,f"{name}-frame-rear",bone,(0,depth),*outline,*opening)
    frame(k,f"{name}-frame-front",bone,(1500-depth,1500),*outline,*opening)
def reducer(k,depth,bar,wall,skin,cap=True):
    """📐 The reducer: two trapezoid plates and two converging walls over a black skin, a wide frame behind and a narrow one ahead."""
    a,b=60+depth,560-depth
    def quad(o,i):
        return [(a,o*(300-i)),(b,o*(200-i)),(b,o*(200-i-wall)),(a,o*(300-i-wall))]
    for name,y in (("floor",(1215,1215+wall)),("top",(1515-wall,1515))):
        sheet(k,f"reducer-{name}","reducer","W",0,[(a,-300),(b,-200),(b,200),(a,300)],y)
    sheet(k,"reducer-wall-right","reducer","W",0,quad(-1,0),(1215,1514))
    sheet(k,"reducer-wall-left","reducer","L" if cap else "W",0,quad(1,0),(1215,1514))
    for name,ink,y in (("floor","L",(1215+wall,1215+wall+skin)),("top","K",(1515-wall-skin,1515-wall))):
        solid(k,f"reducer-skin-{name}","reducer",ink,0,"top",[(-300+wall,a),(-200+wall,b),(200-wall,b),(300-wall,a)],*y,role="texture")
    for name,o in (("right",-1),("left",1)):
        inner=[(a,o*(300-wall)),(b,o*(200-wall)),(b,o*(200-wall-skin)),(a,o*(300-wall-skin))]
        solid(k,f"reducer-skin-{name}","reducer","K",0,"top",[(q,p) for p,q in inner],1215+wall,1515-wall,role="texture")
    frame(k,"reducer-frame-rear","reducer",(60,60+depth),(1185,1545),(-330,330),(1185+bar,1545-bar),(-330+bar,330-bar))
    frame(k,"reducer-frame-front","reducer",(560-depth,560),(1185,1545),(-230,230),(1185+bar,1545-bar),(-230+bar,230-bar))
def bend(k,steps,depth,bar,wall,skin):
    """↪️ The bend: two cheeks, an outer and a toned inner wall over a black skin, one frame to the right and one ahead."""
    far=(1470-depth,-300+depth)
    ring=strip(700,100,steps,far)
    for name,y in (("floor",(1215,1215+wall)),("top",(1515-wall,1515))):
        sheet(k,f"bend-{name}","bend","W",0,ring,y)
    sheet(k,"bend-wall-outer","bend","W",0,strip(700,700-wall,steps,far),(1215,1514),el=150,fr=700)
    sheet(k,"bend-wall-inner","bend","L",0,strip(100+wall,100,steps,far),(1215,1514),el=250,fr=1300)
    inside=strip(700-wall,100+wall,steps,far)
    for name,ink,y in (("floor","L",(1215+wall,1215+wall+skin)),("top","K",(1515-wall-skin,1515-wall))):
        solid(k,f"bend-skin-{name}","bend",ink,0,"top",[(q,p) for p,q in inside],*y,role="texture")
    for name,a,b in (("outer",700-wall,700-wall-skin),("inner",100+wall+skin,100+wall)):
        solid(k,f"bend-skin-{name}","bend","K",0,"top",[(q,p) for p,q in strip(a,b,steps,far)],1215+wall,1515-wall,role="texture")
    frame(k,"bend-frame-front","bend",(1470-depth,1470),(1185,1545),(-180,480),(1185+bar,1545-bar),(-180+bar,480-bar),mouth=True)
    mouth=((690+bar,1350-bar),(1185+bar,1545-bar))
    solid(k,"bend-frame-side","bend","W",0,"side",rect((690,1350),(1185,1545)),-300,-300+depth,hole=rect(*mouth))
    flat(k,"el","bend-frame-side","bend","W",rect((690,1350),(1185,1545)),300)
    flat(k,"fr","bend-frame-side","bend","W",rect((-300,-300+depth),(1185,1545)),1350)
    flat(k,"pl","bend-frame-side","bend","W",rect((690,1350),(-300,-300+depth)),1545)
    flat(k,"el","bend-frame-side-mouth","bend","K",rect(*mouth),300.2,"texture")
def vane(k,name,r,y,side,front,sheets=True):
    """🍃 One guide vane: a black curved sheet with a white edge in each mouth; `side` spans x, `front` spans z."""
    if sheets:
        turn=[(1420-q*math.cos(math.radians(15*i)),-250+q*math.sin(math.radians(15*i))) for q,order in ((r+4,range(7)),(r-4,range(6,-1,-1))) for i in order]
        solid(k,f"vane-{name}","bend","K",0,"top",[(b,a) for a,b in turn],*y,role="texture")
    if side:
        k.box(f"vane-{name}-edge-side","bend","white",(sum(side)/2000,sum(y)/2000,-.272),((side[1]-side[0])/1000,(y[1]-y[0])/1000,.012),material=M[0],role="texture")
        flat(k,"el",f"vane-{name}-edge-side","bend","W",rect(side,y),300.4,"texture")
    if front:
        k.box(f"vane-{name}-edge-front","bend","white",(1.442,sum(y)/2000,sum(front)/2000),(.012,(y[1]-y[0])/1000,(front[1]-front[0])/1000),material=M[0],role="texture")
        flat(k,"fr",f"vane-{name}-edge-front","bend","W",rect(front,y),1470.4,"texture")
def hangers(k,rail,half,nuts=False):
    """🪝 The two trapezes in their service position: a black rail across the pallet and two true M10 rods up beside the stack."""
    for name,x in (("a",400),("b",1100)):
        bone=f"trapeze-{name}"
        slab(k,f"rail-{name}",bone,"K",1,(x-half,x+half),rail,(-400,400))
        for side,z in (("right",-360),("left",360)):
            profile(k,f"rod-{name}-{side}",bone,"K","y",M[1],f"{x},{rail[1]-2},{z},5,5 {x},615,{z},5,5",exp=2)
            if nuts:
                profile(k,f"nut-{name}-{side}",bone,"K","y",M[1],f"{x},165,{z},12,12 {x},182,{z},12,12",exp=2)
def farside(k,name,base,proud,x):
    slab(k,f"{name}-shade-left",name,"L",0,x,(base,base+300),(300,300+proud))
def overhang(k,points,z):
    """🌑 The hard shadow of the overhanging bend on the left side of the duct below it."""
    solid(k,"bend-cast-left","bend","K",0,"side",points,*z,role="texture")
def cross(k,id,bone,z,x,y,r,thin):
    """❌ The cross-breaking of a panel as two crossing pen strokes; z may differ at the two ends."""
    stroke(k,f"{id}-rise",bone,"K",M[0],f"{x[0]},{y[0]},{z[0]},{r} {x[1]},{y[1]},{z[1]},{thin}")
    stroke(k,f"{id}-fall",bone,"K",M[0],f"{x[0]},{y[1]},{z[0]},{r} {x[1]},{y[0]},{z[1]},{thin}")
def sealant(k,id,bone,x,z,y,half,tail=None):
    """🩹 A torn strip of old sealant on a front flange face, thick at one end, with a hanging tail."""
    mark(k,id,bone,"K",3,"z",f"{x},{y},{z[0]},1,{half} {x},{y},{z[1]},1,{half*.6}")
    if tail:
        mark(k,f"{id}-tail",bone,"K",3,"y",f"{x},{tail[1]},{tail[0]},1,2 {x},{y},{tail[0]},1,{half}")
def patch(k,x,y,proud):
    slab(k,"duct-2-patch","duct-2","L",0,x,y,(-300-proud,-300))
def fifty(k):
    for name,z in (("right",(-400,-300)),("middle",(-72.5,72.5)),("left",(300,400))):
        slab(k,f"skid-{name}","pallet","W",2,(150,1350),(0,22),z)
        for at,x in (("rear",(150,295)),("centre",(677.5,822.5)),("front",(1205,1350))):
            slab(k,f"block-{name}-{at}","pallet","L",2,x,(22,100),z)
    for at,x in (("rear",(150,295)),("centre",(677.5,822.5)),("front",(1205,1350))):
        slab(k,f"cross-board-{at}","pallet","L",2,x,(100,122),(-400,400))
    for i,z in enumerate(((-400,-255),(-214,-114),(-72.5,72.5),(114,214),(255,400))):
        slab(k,f"deck-{i+1}","pallet","W",2,(150,1350),(122,144),z)
    stroke(k,"grain-right","pallet","K",M[2],"470,144,-352,4 1010,144,-364,0")
    stroke(k,"grain-left","pallet","K",M[2],"210,144,356,4 372,144,350,0")
    stroke(k,"split-deck","pallet","K",M[2],"152,133,-401,5 330,131,-401,0")
    hangers(k,(144,165),20.5,nuts=True)
    for n,base in ((1,165),(2,525),(3,885)):
        name=f"duct-{n}"
        duct(k,name,base,12,30,6,4)
        farside(k,name,base,2,(12,1488))
        mark(k,f"{name}-dust",name,"L",0,"x",f"560,{base+4},-301,3,1 1486,{base+44},-301,43,1")
        cross(k,f"{name}-cross",name,(-301,-301),(20,1480),(base+6,base+294),5,2)
        corners(k,f"{name}-corner-front",name,(1500,1501.5),(base-30,base+330),(-330,330),56)
        corners(k,f"{name}-corner-rear",name,(-1.5,0),(base-30,base+330),(-330,330),56)
    slab(k,"duct-1-label","duct-1","L",0,(190,330),(330,425),(-304,-300))
    stroke(k,"duct-1-label-torn","duct-1","K",M[0],"196,340,-305,5 290,418,-305,0")
    stroke(k,"duct-3-scratch-long","duct-3","K",M[0],"560,1150,-301,5 700,1010,-301,0")
    stroke(k,"duct-3-scratch-short","duct-3","K",M[0],"600,1155,-301,4 690,1062,-301,0")
    patch(k,(850,1150),(585,785),4)
    for i,(x,y) in enumerate(((870,605),(1000,605),(1130,605),(870,765),(1000,765),(1130,765))):
        mark(k,f"rivet-{i+1}","duct-2","K",0,"x",f"{x-7},{y},-305,7,1 {x+7},{y},-305,7,1")
    sealant(k,"seal-1-high","duct-1",1501,(-60,-250),480,7,(-236,432))
    sealant(k,"seal-1-low","duct-1",1501,(250,80),150,7)
    sealant(k,"seal-2-low","duct-2",1501,(-262,-90),510,7)
    sealant(k,"seal-3-high","duct-3",1501,(-40,262),1200,7,(-28,1140))
    reducer(k,12,30,6,4)
    cross(k,"reducer-cross-side","reducer",(-298,-205),(78,542),(1222,1508),5,2)
    stroke(k,"reducer-cross-top-rise","reducer","K",M[0],"76,1515,-294,5 544,1515,194,2")
    stroke(k,"reducer-cross-top-fall","reducer","K",M[0],"76,1515,294,5 544,1515,-194,2")
    sheet(k,"reducer-cast","reducer","K",0,[(90,-298),(650,-298),(650,130),(562,205),(562,-226),(400,-226)],(1185,1187),role="texture")
    bend(k,12,12,30,6,4)
    vane(k,"small",220,(1225,1505),(1194,1206),(-36,-24))
    vane(k,"middle",360,(1225,1505),(1054,1066),(100,138))
    vane(k,"large",520,(1225,1505),(894,906),(264,276))
    sheet(k,"bend-cheek-shade","bend","L",0,strip(208,100,10,(1456,-286)),(1515,1517),role="texture")
    for name,r,start,end in (("small",220,4,84),("middle",360,6,78),("large",520,3,87)):
        sheet(k,f"bend-arc-{name}","bend","K",0,sliver(r,start,end,13),(1517,1519),role="texture")
    sheet(k,"bend-cast","bend","K",0,arc(98,8,(1486,-298))+[(1486,-298)],(1185,1187),role="texture")
    overhang(k,[(790,1183),(1486,1183),(1486,1040),(1180,1090)],(302,304))
    corners(k,"bend-corner-front","bend",(1470,1471.5),(1185,1545),(-180,480),56)
    for name,x,y,dx,dy in (("low-rear",690,1185,1,1),("low-front",1350,1185,-1,1),("high-rear",690,1545,1,-1),("high-front",1350,1545,-1,-1)):
        points=[(x,y),(x+dx*56,y),(x,y+dy*56)]
        solid(k,f"bend-corner-side-{name}","bend","K",0,"side",points,-301.5,-300,role="texture")
        flat(k,"el",f"bend-corner-side-{name}","bend","K",points,301.5,"texture")
    sealant(k,"seal-bend-front","bend",1471,(20,330),1530,7,(34,1462))
    mark(k,"seal-bend-side","bend","K",3,"x","810,1530,-301,7,1 1090,1530,-301,4,1")
    mark(k,"seal-bend-side-tail","bend","K",3,"y","828,1452,-301,2,1 828,1530,-301,7,1")
def hundred(k):
    for name,z in (("right",(-400,-300)),("middle",(-72.5,72.5)),("left",(300,400))):
        slab(k,f"skid-{name}","pallet","K",2,(150,1350),(0,25),z)
        for at,x in (("rear",(150,295)),("centre",(677.5,822.5)),("front",(1205,1350))):
            slab(k,f"block-{name}-{at}","pallet","L",2,x,(25,95),z)
    slab(k,"deck","pallet","W",2,(150,1350),(95,144),(-400,400))
    hangers(k,(144,165),22)
    for n,base in ((1,165),(2,525),(3,885)):
        name=f"duct-{n}"
        duct(k,name,base,22,40,10,8)
        farside(k,name,base,4,(22,1478))
        mark(k,f"{name}-dust",name,"L",0,"x",f"620,{base+5},-301,4,1 1476,{base+52},-301,51,1")
        cross(k,f"{name}-cross",name,(-302,-302),(36,1464),(base+14,base+286),10,3)
        corners(k,f"{name}-corner-front",name,(1500,1503),(base-30,base+330),(-330,330),72)
    patch(k,(840,1150),(575,790),6)
    sealant(k,"seal-1-high","duct-1",1502,(-40,-240),475,10)
    sealant(k,"seal-3-high","duct-3",1502,(-40,240),1195,10)
    reducer(k,22,40,10,8)
    cross(k,"reducer-cross-side","reducer",(-298,-208),(94,526),(1229,1501),10,3)
    stroke(k,"reducer-crease-top","reducer","K",M[0],"94,1515,280,10 526,1515,-186,3")
    sheet(k,"reducer-cast","reducer","K",0,[(94,-296),(652,-296),(652,120),(562,205),(562,-226),(400,-226)],(1185,1189),role="texture")
    bend(k,8,22,40,10,8)
    vane(k,"small",220,(1233,1497),(1189,1211),(-41,-19))
    vane(k,"middle",360,(1233,1497),(1049,1071),(96,141))
    vane(k,"large",520,(1233,1497),(889,911),(259,281))
    sheet(k,"bend-cheek-shade","bend","L",0,strip(216,100,8,(1446,-276)),(1515,1518),role="texture")
    sheet(k,"bend-arc-middle","bend","K",0,sliver(365,6,80,26),(1518,1522),role="texture")
    sheet(k,"bend-arc-large","bend","K",0,sliver(530,3,86,26),(1518,1522),role="texture")
    sheet(k,"bend-cast","bend","K",0,arc(98,6,(1476,-296))+[(1476,-296)],(1185,1189),role="texture")
    overhang(k,[(790,1181),(1476,1181),(1476,1030),(1180,1085)],(304,308))
    sealant(k,"seal-bend-front","bend",1472,(40,330),1525,10)
def twohundred(k):
    for name,z in (("right",(-400,-300)),("middle",(-72.5,72.5)),("left",(300,400))):
        for at,x in (("rear",(150,295)),("centre",(677.5,822.5)),("front",(1205,1350))):
            slab(k,f"leg-{name}-{at}","pallet","K",2,x,(0,100),z)
    slab(k,"deck","pallet","W",2,(150,1350),(100,144),(-400,400))
    hangers(k,(135,165),22.5)
    for n,base in ((1,165),(2,525),(3,885)):
        name=f"duct-{n}"
        duct(k,name,base,30,50,18,12)
        farside(k,name,base,8,(30,1470))
    patch(k,(800,1120),(560,790),10)
    stroke(k,"duct-1-crease","duct-1","K",M[0],"70,195,-302,20 1430,435,-302,6")
    stroke(k,"duct-3-crease","duct-3","K",M[0],"70,915,-302,20 1430,1155,-302,6")
    reducer(k,30,50,18,12)
    stroke(k,"reducer-crease-top","reducer","K",M[0],"110,1515,262,20 510,1515,-160,6")
    sheet(k,"reducer-cast","reducer","K",0,[(100,-292),(655,-292),(655,120),(562,205),(562,-226),(380,-226)],(1185,1195),role="texture")
    bend(k,6,30,50,18,12)
    vane(k,"middle",360,(1245,1485),(1038,1083),(92,142))
    sheet(k,"bend-arc-large","bend","K",0,sliver(420,4,86,46,8),(1515,1523),role="texture")
    sheet(k,"bend-cast","bend","K",0,arc(98,4,(1466,-292))+[(1466,-292)],(1185,1195),role="texture")
def fivehundred(k):
    slab(k,"pallet-block","pallet","K",2,(150,1350),(0,144),(-400,400))
    hangers(k,(90,165),37.5)
    for n,y in ((1,(135,495)),(2,(495,855)),(3,(855,1215))):
        name=f"duct-{n}"
        mouth=((y[0]+75,y[1]-105),(-255,255))
        solid(k,f"{name}-tube",name,"W",0,"front",rect(y,(-330,330)),0,1500,hole=rect(*mouth))
        solid(k,f"{name}-skin",name,"K",0,"front",rect((mouth[0][0]-1,mouth[0][1]+1),(-256,256)),6,1494,hole=rect((mouth[0][0]+15,mouth[0][1]-15),(-240,240)),role="texture")
        flat(k,"el",f"{name}-tube",name,"W",rect((0,1500),y),330)
        flat(k,"pl",f"{name}-tube",name,"W",rect((0,1500),(-330,330)),y[1])
        ring(k,f"{name}-tube",name,"W",y,(-330,330),*mouth,1500)
        ring(k,f"{name}-skin",name,"K",*mouth,(mouth[0][0]+15,mouth[0][1]-15),(-240,240),1494,"texture")
    wide=[(60,-330),(560,-230),(560,230),(60,330)]
    for name,y in (("floor",(1200,1275)),("top",(1440,1545))):
        sheet(k,f"reducer-{name}","reducer","W",0,wide,y)
    for name,o in (("right",-1),("left",1)):
        sheet(k,f"reducer-wall-{name}","reducer","W",0,[(60,o*330),(560,o*230),(560,o*155),(60,o*255)],(1200,1543))
    quarter=strip(730,70,8,(1500,-300))
    for name,y in (("floor",(1200,1275)),("top",(1440,1545))):
        sheet(k,f"bend-{name}","bend","W",0,quarter,y,el=240,fr=600)
    sheet(k,"bend-wall-outer","bend","W",0,strip(730,655,8,(1500,-300)),(1200,1543),el=150,fr=700)
    sheet(k,"bend-wall-inner","bend","W",0,strip(145,70,8,(1500,-300)),(1200,1543),el=250,fr=1300)
    solid(k,"bend-skin","bend","K",0,"top",[(q,p) for p,q in strip(656,640,8,(1494,-294))],1274,1441,role="texture")
    solid(k,"bend-skin-top","bend","K",0,"top",[(q,p) for p,q in strip(641,144,8,(1494,-294))],1425,1441,role="texture")
    flat(k,"el","bend-face-side","bend","W",rect((690,1350),(1200,1545)),300.1)
    flat(k,"el","bend-mouth-side","bend","K",rect((765,1275),(1275,1440)),300.2,"texture")
    flat(k,"fr","bend-face-front","bend","W",rect((-180,480),(1200,1545)),1500.1)
    flat(k,"fr","bend-mouth-front","bend","K",rect((-105,405),(1275,1440)),1500.2,"texture")
    sheet(k,"reducer-cast","reducer","K",0,[(120,-326),(680,-326),(680,110),(562,210),(562,-256),(420,-256)],(1195,1225),role="texture")
def figure(k,s):
    {"50":fifty,"100":hundred,"200":twohundred,"500":fivehundred}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)

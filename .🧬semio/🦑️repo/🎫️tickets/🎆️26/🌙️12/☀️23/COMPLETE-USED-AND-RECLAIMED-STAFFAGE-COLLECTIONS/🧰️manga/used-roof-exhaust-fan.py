"""🍄️ A used roof exhaust fan sits strapped on its pallet: a wide white mushroom hat with one hard black crescent over an open black cage and a toned wheel, two white lifting straps folded over the hat, a white switch box with a black knob, and an open roof curb with a black inside beside it."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-roof-exhaust-fan"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["aluminium","galvanised-steel","motor-housing","grey-plastic","cable-sheath","softwood","steel-strap","polyester-webbing"]
ALU,GALV,MOTOR,PLASTIC,CABLE,WOOD,STEEL,WEB=range(8)
NOTES=text("A used roof exhaust fan sits strapped on its pallet: a wide white mushroom hat with one hard black crescent over an open black cage and a toned wheel, two lifting straps folded over the hat, a white switch box with a black knob, and an open roof curb with a black inside beside it.","Ein gebrauchter Dachventilator steht festgebunden auf seiner Palette: ein breiter weißer Pilzhut mit einer harten schwarzen Schattensichel über einem offenen schwarzen Käfig und einem getönten Laufrad, zwei Hebebänder über den Hut gefaltet, ein weißer Schalterkasten mit schwarzem Knopf und daneben ein offener Dachsockel mit schwarzer Innenseite.")
DECISIONS=bilingual_decisions([
["White hat with one slim black crescent lying on the flank above a black rim bead, two toned chalk patches, one splash and grease runs; black guard of hoops and wires in front of seven toned blades on a white ring; white base plate with four black cut screws and grinder strokes; white switch box, black knob with a white pointer, cut cable; white lifting straps against one black steel strap; white deck boards, toned blocks, black ground boards, two cracks; curb of white sheet with a toned far side, a black shadow wedge, a timber frame and one black and one toned inner wall.","Weißer Hut mit einer schmalen schwarzen Sichel auf der Flanke über einer schwarzen Randsicke, zwei getönten Kreideflecken, einem Klecks und Fettläufern; schwarzes Gitter aus Reifen und Drähten vor sieben getönten Schaufeln auf weißem Ring; weiße Grundplatte mit vier schwarzen abgetrennten Schrauben und Schleifstrichen; weißer Schalterkasten, schwarzer Knopf mit weißem Zeiger, abgeschnittenes Kabel; weiße Hebebänder gegen ein schwarzes Stahlband; weiße Deckbretter, getönte Klötze, schwarze Bodenbretter, zwei Risse; Sockel aus weißem Blech mit getönter Rückseite, schwarzem Schattenkeil, Holzrahmen und einer schwarzen und einer getönten Innenwand."],
["White hat with a slim black crescent above the white rim and one toned patch; three hoops and eight wires in front of one toned wheel with an open eye; black base tray with a white top and four black screws; black lifting straps and steel strap; deck as one slab with black gaps; curb with a white frame, one black and one toned inner wall.","Weißer Hut mit schmaler schwarzer Sichel über dem weißen Rand und einem getönten Fleck; drei Reifen und acht Drähte vor einem getönten Laufrad mit offenem Auge; schwarze Grundwanne mit weißer Oberseite und vier schwarzen Schrauben; schwarze Hebebänder und schwarzes Stahlband; Deck als eine Platte mit schwarzen Fugen; Sockel mit weißem Rahmen, einer schwarzen und einer getönten Innenwand."],
["White hat with a black crescent over six black posts and a black wheel, black tray with a white top, black feet under a white deck, white switch block, black straps, white curb with a black rim.","Weißer Hut mit schwarzer Sichel über sechs schwarzen Stäben und einem schwarzen Laufrad, schwarze Wanne mit weißer Oberseite, schwarze Füße unter weißem Deck, weißer Schalterblock, schwarze Bänder, weißer Sockel mit schwarzem Rand."],
["A sign: white hat on a black drum on a white block, crossed by one black strap, beside a white curb with a black rim.","Ein Zeichen: weißer Hut auf schwarzer Trommel auf weißem Block, überquert von einem schwarzen Band, daneben ein weißer Sockel mit schwarzem Rand."]],
["True hat, plate, wheel, pallet, curb and straps; guard bars 8 mm at 1:50, 14 mm at 1:100 and 32 mm at 1:200 instead of 4 mm, steel strap 6 mm thick and 30 mm wide at 1:200, 75 mm at 1:500; the crescent stands 5 to 10 mm proud.","Hut, Platte, Laufrad, Palette, Sockel und Bänder in wahrer Größe; Gitterstäbe 8 mm bei 1:50, 14 mm bei 1:100 und 32 mm bei 1:200 statt 4 mm, Stahlband 6 mm dick und 30 mm breit bei 1:200, 75 mm bei 1:500; die Sichel steht 5 bis 10 mm vor."],
["Mineral wool and shaft; posts, nozzle, link, cables' bends and marks from 1:100; screws, knob, cable and deck gaps from 1:200; cage, lifting straps, crescent and switch pointer at 1:500.","Mineralwolle und Welle; Stützen, Einlaufdüse, Ring, Kabelbogen und Spuren ab 1:100; Schrauben, Knopf, Kabel und Deckfugen ab 1:200; Käfig, Hebebänder, Sichel und Schalterzeiger bei 1:500."])
VOLUME_DECISIONS=DECISIONS
FOOT=144
CURB=-960
HAT={"50":((375,200),(375,232),(370,256),(358,282),(338,308),(312,334),(280,361),(243,389),(204,416),(162,441),(118,461),(72,473),(30,479),(0,480)),
"100":((375,200),(375,236),(362,274),(332,314),(286,357),(228,400),(160,442),(84,470),(0,480)),
"200":((375,200),(375,238),(360,278),(328,319),(282,360),(222,403),(156,443),(80,470),(0,480)),
"500":((375,215),(375,262),(300,347),(150,446),(0,480))}
def clockwise(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def _dot4(a,b):
    return sum(p*q for p,q in zip(a,b))
def metres(points):
    return [(a/1000,b/1000) for a,b in points]
def circle(r,n=40):
    return [(r*math.sin(math.tau*i/n)/1000,r*math.cos(math.tau*i/n)/1000) for i in range(n)]
def square(cx,h):
    return [(-h/1000,(cx-h)/1000),(h/1000,(cx-h)/1000),(h/1000,(cx+h)/1000),(-h/1000,(cx+h)/1000)]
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
    """🔖️ A flat patch `proud` millimetres on a face: `right` with an outline (x, y), `ahead` with (z, y), `top` with (x, z)."""
    pts,a,b=metres(outline),at/1000,(at+(-proud if face=="right" else proud))/1000
    plane,profile={"right":("side",pts),"ahead":("front",[(y,z) for z,y in pts]),"top":("top",[(z,x) for x,z in pts])}[face]
    k.ext(id,bone,SWATCH[ink],plane,clockwise(profile),min(a,b),max(a,b),material=M[slot],role=role)
    {"right":k.el,"ahead":k.fr,"top":k.pl}[face](id,bone,P(pts),SWATCH[ink],role=role,z=-b if face=="right" else b if plan is None else plan)
def pen(k,id,bone,ink,slot,ends,role="texture",views="efp",z=None):
    """🖌️ One round stroke `x,y,z,r x,y,z,r` in millimetres."""
    (a,r),(b,t)=[(tuple(float(v)/1000 for v in sample.split(",")[:3]),float(sample.split(",")[3])/1000) for sample in ends.split()]
    depth=z or (max(r-a[2],t-b[2]),max(a[0]+r,b[0]+t),max(a[1]+r,b[1]+t))
    k.cone(id,bone,SWATCH[ink],a,b,r,t,z=tuple(o if v in views else None for o,v in zip(depth,"efp")),material=M[slot],role=role)
def ring(k,id,bone,ink,slot,r1,r0,y0,y1,role="body",views="ef",turned=False):
    """⭕️ One round ring or disc about the axis of the fan between two heights above the fan base."""
    a,b,r=(FOOT+y0)/1000,(FOOT+y1)/1000,r1/1000
    if k.m:
        if r0:
            k.m.ext(id,bone,SWATCH[ink],"top",clockwise(circle(r1)),a,b,holes=[clockwise(circle(r0))],material=M[slot],role=role)
        else:
            k.m.rev(id,bone,SWATCH[ink],(0,0,0),(0,1,0),[(a,0),(a,r),(b,r),(b,0)],material=M[slot],role=role)
    if turned:
        k.loft(id,bone,SWATCH[ink],"y",[(0,a,0,r,r),(0,b,0,r,r)],e=2,z=(r,r,b),role=role,material=M[slot],d3=False)
        return
    for v,add in (("e",k.el),("f",k.fr)):
        if v in views:
            add(id,bone,P([(-r,a),(r,a),(r,b),(-r,b)]),SWATCH[ink],role=role,z=r)
    if "p" in views:
        k.pl(id,bone,E(0,0,r,r),SWATCH[ink],role=role,z=b)
def plate(k,id,ink,y0,y1,views="efp",role="body"):
    """⬜️ The square base plate, or its rim, with the round inlet hole."""
    a,b=(FOOT+y0)/1000,(FOOT+y1)/1000
    k.ext(id,"unit",SWATCH[ink],"top",clockwise(square(0,297.5)),a,b,holes=[clockwise(circle(155))],material=M[GALV],role=role)
    for v,add in (("e",k.el),("f",k.fr)):
        if v in views:
            add(id,"unit",P([(-.2975,a),(.2975,a),(.2975,b),(-.2975,b)]),SWATCH[ink],role=role,z=.2975)
    if "p" in views:
        k.pl(id,"unit",P([(-.2975,-.2975),(.2975,-.2975),(.2975,.2975),(-.2975,.2975)]),SWATCH[ink],role=role,z=b)
def turned_plate(k,id,bone,ink,slot,sections,cols,z,role="texture"):
    """🩹️ A thin loft standing in its own frame of three world directions: rows `(world point in metres, half width, half thickness)`."""
    if k.m:
        turn=_quat([[c[i] for c in cols] for i in range(3)])
        k.m.put(id,bone,SWATCH[ink],"loft",{"sections":[{"at":list(p),"rx":w,"ry":t,"exponent":12,"rotation":turn} for p,w,t in sections],"capStart":True,"capEnd":True},role=role,material=M[slot])
    if k.a:
        f=k.frames[bone]
        turn=_quat([[_dot(f[axis],c) for c in cols] for axis in "uvw"])
        k._shape(z,id,bone,SWATCH[ink],role,None,[{"at":k.local(bone,p),"rx":w,"ry":t,"exponent":12,"rotation":turn} for p,w,t in sections])
def blade(k,i,deg,ink,half,role="body"):
    """🍃️ One backward-swept sheet blade of the wheel, from the eye to the rim."""
    a,b=math.radians(deg),math.radians(deg+50)
    p,q=(130*math.cos(a),130*math.sin(a)),(198*math.cos(b),198*math.sin(b))
    n=math.hypot(q[0]-p[0],q[1]-p[1])
    d=((q[0]-p[0])/n,(q[1]-p[1])/n)
    x,z=(p[0]+q[0])/2000,(p[1]+q[1])/2000
    turned_plate(k,f"blade-{i+1}","impeller",ink,GALV,[((x,y,z),n/2000,half/1000) for y in (.253,.356)],((d[0],0,d[1]),(d[1],0,-d[0]),(0,1,0)),(max(-p[1],-q[1])/1000,max(p[0],q[0])/1000,.356),role)
class Hat:
    """🎩️ The spun hat of one scale as a white shell, with the black crescent and the marks that lie on it."""
    def __init__(self,s,wall):
        self.rows,self.wall=HAT[s],wall
    def normal(self,i):
        a,b=self.rows[max(i-1,0)],self.rows[min(i+1,len(self.rows)-1)]
        n=math.hypot(b[0]-a[0],b[1]-a[1])
        return ((b[1]-a[1])/n,(a[0]-b[0])/n) if 0<i<len(self.rows)-1 else ((1,0) if i==0 else (0,1))
    def offset(self,t):
        return [(max(r-self.normal(i)[0]*t,0),y-self.normal(i)[1]*t) for i,(r,y) in enumerate(self.rows)]
    @staticmethod
    def radius(rows,y):
        return next((p[0]+(q[0]-p[0])*(y-p[1])/(q[1]-p[1]) for p,q in zip(rows,rows[1:]) if p[1]<=y<=q[1] and q[1]>p[1]),0)
    def on(self,deg,y,out):
        """📍️ A world point in metres `out` millimetres over the white shell at an angle and a height."""
        t=math.radians(deg)
        i=next(i for i in range(len(self.rows)-1) if self.rows[i][1]<=y<=self.rows[i+1][1])
        a,b=self.rows[i],self.rows[i+1]
        n=math.hypot(b[0]-a[0],b[1]-a[1])
        nr,ny=(b[1]-a[1])/n,(a[0]-b[0])/n
        r=self.radius(self.rows,y)+nr*out
        return (r*math.cos(t)/1000,(FOOT+y+ny*out)/1000,r*math.sin(t)/1000),(nr,ny)
    def shell(self,outer,inner):
        loop=[((FOOT+y)/1000,r/1000) for r,y in outer]+[((FOOT+y)/1000,r/1000) for r,y in inner[::-1]]
        return loop+loop[:1]
    def draw(self,k):
        foot=self.rows[0][1]
        if k.m:
            inner=self.offset(self.wall)
            inner[0]=(inner[0][0],foot)
            k.m.rev("cowl","unit","white",(0,0,0),(0,1,0),self.shell(self.rows,inner),material=M[ALU],role="body")
        dome=[(r/1000,(FOOT+y)/1000) for r,y in self.rows]
        outline=dome+[(-r,y) for r,y in dome[-2::-1]]
        k.el("cowl","unit",P(outline),"white",z=.375)
        k.fr("cowl","unit",P(outline),"white",z=.375)
        k.pl("cowl","unit",E(0,0,.375,.375),"white",z=.624)
    def crescent(self,k,towards,half,low,high,thick,out=1):
        """🌙️ The shadow as one slim band lying on the flank above the rim: flat below, arched above, running out to a point at both ends `half` degrees either side of `towards`."""
        sections,n=[],round(half/2)
        for i in range(n+1):
            s=1-2*i/n
            t=math.radians(towards+half*s)
            top=low+max(high*(1-s*s)**.8,3)
            a,b=(self.radius(self.rows,low),low),(self.radius(self.rows,top),top)
            length=math.hypot(b[0]-a[0],b[1]-a[1])
            up=((b[0]-a[0])/length,(b[1]-a[1])/length)
            r,y=(a[0]+b[0])/2+up[1]*out,(a[1]+b[1])/2-up[0]*out
            c,q=math.cos(t),math.sin(t)
            sections.append(((r*c/1000,(FOOT+y)/1000,r*q/1000),length/2000,((up[0]*c,up[1],up[0]*q),(up[1]*c,-up[0],up[1]*q),(q,0,-c))))
        def band(frame,place,rows):
            last,made=None,[]
            for p,w,cols in rows:
                turn=_quat([[_dot(axis,c) for c in cols] for axis in frame])
                if last and _dot4(last,turn)<0:
                    turn=[-v for v in turn]
                last=turn
                made.append({"at":place(p),"rx":w,"ry":thick/1000,"exponent":12,"rotation":turn})
            return made
        if k.m:
            k.m.put("cowl-shade","unit","black","loft",{"sections":band(((1,0,0),(0,1,0),(0,0,1)),list,sections),"capStart":True,"capEnd":True},role="texture",material=M[ALU])
        if k.a:
            f=k.frames["unit"]
            for z,rows in (((.3752,None,None),[row for row in sections if row[0][2]<=.004]),((None,.3752,.6242),sections)):
                k._shape(z,"cowl-shade","unit","black","texture",None,band([f[axis] for axis in "uvw"],lambda p:k.local("unit",p),rows))
    def seen(self,deg,layer):
        return tuple(o if on else None for o,on in zip((.3753+layer,.3753+layer,.6243+layer),(math.sin(math.radians(deg))<0,math.cos(math.radians(deg))>0,True)))
    def stroke(self,k,id,a,b,r,t=0,out=1):
        """🖌️ One tapered stroke on the hat between two points `(angle, height)`."""
        p,q=self.on(*a,out)[0],self.on(*b,out)[0]
        k.cone(id,"unit","black",p,q,r/1000,t/1000,z=self.seen((a[0]+b[0])/2,.0002),material=M[ALU])
    def patch(self,k,id,ink,deg,y,rows,proud=3):
        """🩹️ One thin tangent patch, rows `(up along the hat, half width, shift)`."""
        c,(nr,ny)=self.on(deg,y,proud-2)
        t=math.radians(deg)
        n=(nr*math.cos(t),ny,nr*math.sin(t))
        u=(-math.sin(t),0,math.cos(t))
        up=(u[1]*n[2]-u[2]*n[1],u[2]*n[0]-u[0]*n[2],u[0]*n[1]-u[1]*n[0])
        turned_plate(k,id,"unit",ink,ALU,[(tuple(c[i]+up[i]*v/1000+u[i]*w/1000 for i in range(3)),h/1000,.002) for v,h,w in rows],(u,n,up),self.seen(deg,.0001))
def strap(k,path,half,thick,ink="K"):
    """🎗️ Both halves of the steel strap, `(height, distance from the middle)` from the deck edge to the crown, each on its own bone."""
    for name,side in (("left",1),("right",-1)):
        bone=f"strap-{name}"
        outer=[]
        for i,(y,z) in enumerate(path):
            a,b=path[max(i-1,0)],path[min(i+1,len(path)-1)]
            n=math.hypot(b[0]-a[0],b[1]-a[1])
            outer.append((y-(b[1]-a[1])/n*thick,z+(b[0]-a[0])/n*thick))
        k.ext(bone+"-band",bone,SWATCH[ink],"front",clockwise([(y/1000,side*z/1000) for y,z in path+outer[::-1]]),(150-half)/1000,(150+half)/1000,material=M[STEEL],role="texture")
        middle=[((p[0]+q[0])/2,(p[1]+q[1])/2) for p,q in zip(path,outer)]
        for i,(p,q) in enumerate(zip(middle,middle[1:])):
            n=math.hypot(q[0]-p[0],q[1]-p[1])/4
            p,q=(p[0]-(q[0]-p[0])/n,p[1]-(q[1]-p[1])/n),(q[0]+(q[0]-p[0])/n,q[1]+(q[1]-p[1])/n)
            k.limb(f"{bone}-band-{i+1}",bone,SWATCH[ink],[(0,(y-FOOT)/1000,side*(z-300)/1000,half/1000,thick/2000) for y,z in (p,q)],e=12,z=(.3815 if side<0 else -.01,.3815,.63),role="texture",d3=False,turn=False)
def slings(k,ink,slot,leg,half,thick,eye,role):
    """🪢️ Both lifting straps: the run under the plate, two legs over the hat and the folded eye on its hinge."""
    for name,z in (("left",187.5),("right",-187.5)):
        bone=f"sling-{name}"
        span={"kind":"extruded","sweep":"w","z0":(z-half)/1000,"z1":(z+half)/1000}
        for part,sign,front in (("leg-front",1,.3765),("leg-rear",-1,-.29)):
            pts=metres([(sign*x,y) for x,y in leg])
            k.ext(f"{bone}-{part}",bone,SWATCH[ink],"side",clockwise(pts),(z-half)/1000,(z+half)/1000,material=M[slot],role=role)
            k.el(f"{bone}-{part}",bone,P(pts),SWATCH[ink],role=role,z=.3765 if z<0 else -.17,solid=span)
            k.fr(f"{bone}-{part}",bone,P(pts),SWATCH[ink],role=role,z=front,solid=span)
            k.pl(f"{bone}-{part}",bone,P(pts),SWATCH[ink],role=role,z=.626,solid=span)
        slab(k,f"{bone}-run",bone,ink,slot,(-303,303),(FOOT-thick,FOOT),(z-half,z+half),role=role,plan=.1435)
        for part,sign in (("a",1),("b",-1)):
            k.limb(f"{bone}-eye-{part}",f"{bone}-eye",SWATCH[ink],[(sign*.13,0,0,half/1000,thick/2000),(0,eye/1000,0,half/1000,thick/2000)],e=12,z=(.4 if z<0 else -.18,.143,.627),role=role,material=M[slot],turn=False)
def curb(k,ink,flange,wall,top,cap,shade,proud,corner,rear):
    """🏠️ The open roof curb: flange, four sheet walls, the frame on top and the inner walls turned away from the light, one black and one toned."""
    def hollow(id,ink,slot,outer,inner,y0,y1,plan):
        k.ext(id,"curb",SWATCH[ink],"top",clockwise(square(CURB,outer)),y0/1000,y1/1000,holes=[clockwise(square(CURB,inner))],material=M[slot],role="body")
        for add,c,z in ((k.el,CURB,outer/1000),(k.fr,0,(CURB+outer)/1000)):
            add(id,"curb",P(metres([(c-outer,y0),(c+outer,y0),(c+outer,y1),(c-outer,y1)])),SWATCH[ink],z=z)
        k.pl(id,"curb",P(metres([(CURB-outer,-outer),(CURB+outer,-outer),(CURB+outer,outer),(CURB-outer,outer)])),SWATCH[ink],z=plan)
    hollow("curb-flange","W",GALV,420,wall[0],0,flange,.012)
    hollow("curb-wall","W",GALV,wall[0],wall[1],flange,cap,.02)
    hollow("curb-frame",ink,WOOD,wall[0],wall[1],cap,top,.03)
    k.pl("curb-opening","curb",P(metres([(CURB-wall[1],-wall[1]),(CURB+wall[1],-wall[1]),(CURB+wall[1],wall[1]),(CURB-wall[1],wall[1])])),"white",z=.04)
    i=wall[1]
    if rear:
        slab(k,"curb-inside-rear","curb",rear,GALV,(CURB-i,CURB-i+shade),(0,cap-6),(-i+shade,i),role="texture",views="")
    slab(k,"curb-inside-right","curb","K",GALV,(CURB-i,CURB+i),(0,cap-6),(-i,-i+shade),role="texture",views="p",plan=.05)
    o=wall[0]
    slab(k,"curb-face-left","curb","D",GALV,(CURB-o+6,CURB+o-6),(flange+4,cap-4),(o,o+proud),role="texture",views="")
    mark(k,"curb-shadow","curb","K",GALV,"right",[(CURB+o-corner[0],cap),(CURB+o,cap),(CURB+o,flange),(CURB+o-corner[1],flange)],-o,proud)
def guard(k,hoops,half,wires,r,offset,top,radius=290):
    """🥁️ The open bird guard: flat hoops and upright wires on their own bone."""
    for i,y in enumerate(hoops):
        ring(k,f"guard-hoop-{i+1}","guard","K",GALV,radius+half,radius-half,y-half,y+half,role="texture")
    for i in range(wires):
        a=math.radians(offset+360*i/wires)
        x,z=radius*math.cos(a),radius*math.sin(a)
        pen(k,f"guard-wire-{i+1}","guard","K",GALV,f"{x:.1f},{FOOT+30+r},{z:.1f},{r} {x:.1f},{FOOT+top},{z:.1f},{r}",views="ef")
def fifty(k):
    for i,z in enumerate((-250,0,250)):
        slab(k,f"ground-board-{i+1}","pallet","K",WOOD,(-400,400),(0,22),(z-50,z+50),views="ef" if z<0 else "f")
        for n,x in enumerate((-350,0,350)):
            slab(k,f"block-{n+1}-{i+1}","pallet","L",WOOD,(x-50,x+50),(22,100),(z-50,z+50),views=("e" if z<0 else "")+("f" if x>0 else ""))
    for n,x in enumerate((-350,0,350)):
        slab(k,f"stringer-{n+1}","pallet","W",WOOD,(x-50,x+50),(100,122),(-300,300),views="efp")
    for i,z in enumerate((-250,-125,0,125,250)):
        slab(k,f"deck-{i+1}","pallet","L" if i==3 else "W",WOOD,(-400,400),(122,144),(z-50,z+50),views="efp" if z==-250 else "fp")
    pen(k,"crack-deck","pallet","K",WOOD,"400,145,-118,5 318,145,-104,0",views="p")
    pen(k,"crack-deck-2","pallet","K",WOOD,"-400,145,262,6 -290,145,246,0",views="p")
    pen(k,"grain-1","pallet","K",WOOD,"-372,34,-301,5 -334,88,-301,0",views="e")
    pen(k,"grain-2","pallet","K",WOOD,"22,30,-301,5 -8,82,-301,0",views="e")
    pen(k,"grain-3","pallet","K",WOOD,"332,92,-301,5 372,40,-301,0",views="e")
    pen(k,"grain-4","pallet","K",WOOD,"401,36,-272,5 401,86,-232,0",views="f")
    pen(k,"grain-5","pallet","K",WOOD,"401,88,20,5 401,34,-14,0",views="f")
    slab(k,"strap-under","pallet","K",STEEL,(142,158),(116,122),(-306,306),role="texture",views="")
    for name,z in (("left",(300,306)),("right",(-306,-300))):
        slab(k,f"strap-side-{name}","pallet","K",STEEL,(142,158),(116,144),z,role="texture",views="ef")
    curb(k,"W",12,(293,245),428,398,12,3,(84,30),"D")
    for i,(x,y) in enumerate(((-1160,413),(-952,414),(-748,412))):
        mark(k,f"frame-nail-{i+1}","curb","K",WOOD,"right",[(x-7,y-5),(x+5,y-7),(x+7,y+5),(x-5,y+7)],-293,1)
    mark(k,"sheet-lap","curb","K",GALV,"right",[(-1121,14),(-1111,14),(-1111,396),(-1121,396)],-293,3)
    for i,(x0,y0,x1,y1,r) in enumerate(((-1070,150,-930,214,8),(-1040,132,-946,176,6),(-990,300,-900,316,6))):
        pen(k,f"carry-scuff-{i+1}","curb","K",GALV,f"{x0},{y0},-294,{r} {x1},{y1},-294,0",views="e")
    mark(k,"flange-shadow","curb","K",GALV,"top",[(-667,-262),(-612,-206),(-612,293),(-667,293)],12,3,plan=.013)
    for i,(x,z) in enumerate(((-1322,-200),(-1322,200),(-580,-240),(-580,200),(-1160,-358),(-760,-358),(-1160,358),(-760,358))):
        pen(k,f"flange-hole-{i+1}","curb","K",GALV,f"{x},10,{z},9 {x},13,{z},9",views="p",z=(0,0,.014))
    for i,(z0,z1) in enumerate(((-293,-245),(245,293))):
        mark(k,f"frame-joint-{i+1}","curb","K",WOOD,"top",[(-1210,z0),(-1200,z0),(-1200,z1),(-1210,z1)],428,2,plan=.045)
    if k.m:
        k.m.ext("skirt","unit","white","top",clockwise(square(0,297.5)),.144,.171,holes=[clockwise(square(0,294))],material=M[GALV])
    plate(k,"base-plate","W",27,30,views="p")
    for v,add in (("e",k.el),("f",k.fr)):
        add("skirt","unit",P([(-.2975,.144),(.2975,.144),(.2975,.174),(-.2975,.174)]),"white",z=.2975)
    for i,(x,z) in enumerate(((270,270),(-270,270),(-270,-270),(270,-270))):
        pen(k,f"cut-screw-{i+1}","unit","K",GALV,f"{x},174,{z},13 {x},180,{z},13")
        s=1 if x>0 else -1
        t=1 if z>0 else -1
        for n,(dx,dz) in enumerate(((22,-34),(26,-52))):
            pen(k,f"grinder-{i+1}-{n+1}","unit","K",GALV,f"{x+s*18},175,{z+t*dz},5 {x-s*16},175,{z+t*(dz-14)},0",views="p")
    if k.m:
        k.m.rev("nozzle","unit","white",(0,0,0),(0,1,0),[(.174,.155),(.194,.137),(.22,.123),(.236,.12),(.236,.114),(.22,.117),(.194,.131),(.174,.149),(.174,.155)],material=M[GALV])
    for add in (k.el,k.fr):
        add("nozzle","unit",P([(-.155,.174),(.155,.174),(.137,.194),(.123,.22),(.12,.236),(-.12,.236),(-.123,.22),(-.137,.194)]),"white",z=.1)
    for i,(x,z) in enumerate(((190,190),(-190,190),(-190,-190),(190,-190))):
        pen(k,f"post-{i+1}","unit","K",GALV,f"{x},182,{z},8 {x},400,{z},8",views="ef")
    ring(k,"top-plate","unit","K",GALV,300,20,254,262.5)
    ring(k,"shroud","impeller","W",GALV,200,125,105,110,turned=True)
    for i,deg in enumerate((8,59,111,162,214,265,317)):
        blade(k,i,deg,"D",3)
    ring(k,"back-plate","impeller","K",GALV,200,0,212,218,turned=True)
    ring(k,"hub","impeller","K",GALV,36,0,165,212,turned=True)
    if k.m:
        k.m.rev("motor","unit","tone-dark",(0,0,0),(0,1,0),[(.407,0),(.407,.08),(.584,.08),(.584,0)],material=M[MOTOR])
        for i,a in enumerate((45,135,225,315)):
            c,s=math.cos(math.radians(a)),math.sin(math.radians(a))
            k.m.cap(f"cowl-bracket-{i+1}","unit","black",(.27*c,.412,.27*s),(.352*c,.412,.352*s),.006,.006,role="texture",material=M[GALV])
    guard(k,(45,85,125,165,205),4,16,4,11.25,256)
    slab(k,"switch-bracket","unit","D",GALV,(297.5,301),(146,309),(-45,45))
    slab(k,"switch-box","unit","W",PLASTIC,(301,365),(199,299),(-40,40))
    slab(k,"switch-shade","unit","K",PLASTIC,(303,363),(201,297),(40,42),role="texture",views="f")
    mark(k,"switch-seam","unit","K",PLASTIC,"right",[(344,200),(352,200),(352,298),(344,298)],-40,2)
    if k.m:
        k.m.rev("switch-knob","unit","black",(0,.249,0),(1,0,0),[(.365,0),(.365,.024),(.3855,.022),(.3855,0)],material=M[PLASTIC],role="texture")
    k.el("switch-knob","unit",P([(.365,.225),(.3855,.227),(.3855,.271),(.365,.273)]),"black",role="texture",z=.024)
    k.fr("switch-knob","unit",E(0,.249,.024,.024),"black",role="texture",z=.3855)
    k.pl("switch-knob","unit",P([(.365,-.024),(.3855,-.022),(.3855,.022),(.365,.024)]),"black",role="texture",z=.273)
    mark(k,"switch-pointer","unit","W",PLASTIC,"ahead",[(-16,238),(-10,232),(16,260),(10,266)],385.5,1)
    pen(k,"cable-tail","unit","K",CABLE,"333,204,18,6 333,164,24,6")
    pen(k,"cable-tail-strand","unit","K",CABLE,"333,164,24,4 336,148,34,0")
    pen(k,"cable-motor","unit","K",CABLE,"333,294,-20,6 333,396,-20,6")
    pen(k,"cable-motor-bend","unit","K",CABLE,"333,396,-20,6 300,402,-20,6")
    hat=Hat("50",5)
    hat.draw(k)
    ring(k,"cowl-bead","unit","K",ALU,377,374,30+200,30+208,role="texture")
    hat.crescent(k,25,64,250,60,4)
    hat.patch(k,"chalk-1","L",-112,318,((-34,16,-8),(-8,40,0),(18,34,10),(36,12,16)))
    hat.patch(k,"chalk-2","L",-64,404,((-30,20,6),(0,38,0),(28,16,-10)))
    hat.patch(k,"chalk-3","L",202,396,((-36,18,10),(-6,46,0),(24,36,-8),(40,14,-14)))
    hat.patch(k,"splash","K",118,424,((-16,9,2),(0,17,0),(14,8,-4)))
    for i,(a,b,r) in enumerate((((118,408),(117,352),7),((113,416),(108,382),5),((124,412),(128,374),5))):
        hat.stroke(k,f"splash-run-{i+1}",a,b,r)
    for i,(deg,y,r) in enumerate(((-152,250,6),(-128,272,7),(-101,246,6),(-80,262,6),(-48,256,7),(68,262,7),(82,248,6),(160,266,7),(-170,252,6))):
        hat.stroke(k,f"grease-run-{i+1}",(deg,y),(deg+.6,203),r,3)
    pen(k,"cowl-bolt","unit","K",ALU,"0,612,0,14 0,613,0,14",z=(.376,.376,.6245))
    slings(k,"W",WEB,((299,139),(332,344),(332,376),(324,408),(301,446),(248,491),(166,539),(129,554),(132,560),(169,545),(252,497),(306,450),(330,411),(338,377),(338,343),(305,139)),12,5,240,"body")
    for i in range(8):
        a,b=math.tau*i/8,math.tau*(i+1)/8
        k.cone(f"sling-link-{i+1}","sling-left-eye","black",(.025*math.cos(a),.252+.025*math.sin(a),0),(.025*math.cos(b),.252+.025*math.sin(b),0),.005,.005,z=(-.18,.144,.6275),local=True,material=M[GALV])
    strap(k,[(144,300),(344,347),(376,347),(408,338),(446,313),(491,263),(533,207),(544,194),(552,174),(570,116),(590,52),(594,0)],8,6)
    k.box("strap-seal","strap-left","black",(.15,.6,.034),(.03,.01,.046),material=M[STEEL],role="texture")
    k.limb("strap-seal","strap-left","black",[(0,.456,-.289,.015,.005),(0,.456,-.243,.015,.005)],e=12,z=(-.009,.382,.6305),role="texture",d3=False,turn=False)
def hundred(k):
    for i,z in enumerate((-250,0,250)):
        slab(k,f"ground-board-{i+1}","pallet","K",WOOD,(-400,400),(0,22),(z-50,z+50),views="ef" if z<0 else "f")
        for n,x in enumerate((-350,0,350)):
            slab(k,f"block-{n+1}-{i+1}","pallet","L",WOOD,(x-50,x+50),(22,100),(z-50,z+50),views=("e" if z<0 else "")+("f" if x>0 else ""))
    slab(k,"deck","pallet","W",WOOD,(-400,400),(100,144),(-300,300))
    for i,z in enumerate((-187.5,-62.5,62.5,187.5)):
        slab(k,f"deck-gap-{i+1}","pallet","K",WOOD,(-398,398),(142,145),(z-11,z+11),role="texture",views="p",plan=.1441)
    pen(k,"crack-deck","pallet","K",WOOD,"400,146,-112,11 290,146,-92,0",views="p")
    for name,z in (("left",(300,306)),("right",(-306,-300))):
        slab(k,f"strap-side-{name}","pallet","K",STEEL,(141,159),(94,144),z,role="texture",views="ef")
    curb(k,"W",20,(293,238),400,358,22,5,(100,40),"D")
    pen(k,"carry-scuff","curb","K",GALV,"-1080,140,-296,12 -930,206,-296,0",views="e")
    plate(k,"base-tray","K",0,24,views="ef")
    plate(k,"base-plate","W",24,30,views="p")
    for i,(x,z) in enumerate(((268,268),(-268,268),(-268,-268),(268,-268))):
        pen(k,f"cut-screw-{i+1}","unit","K",GALV,f"{x},172,{z},18 {x},178,{z},18")
    ring(k,"top-plate","unit","K",GALV,300,20,246,262.5)
    ring(k,"wheel","impeller","D",GALV,200,125,105,212,turned=True)
    ring(k,"back-plate","impeller","K",GALV,200,0,212,218,turned=True)
    if k.m:
        k.m.rev("motor","unit","tone-dark",(0,0,0),(0,1,0),[(.407,0),(.407,.08),(.58,.08),(.58,0)],material=M[MOTOR])
    guard(k,(52,104,156),7,8,7,22.5,246)
    slab(k,"switch-bracket","unit","K",GALV,(297.5,302),(146,309),(-45,45))
    slab(k,"switch-box","unit","W",PLASTIC,(302,365),(196,300),(-42,42))
    if k.m:
        k.m.rev("switch-knob","unit","black",(0,.249,0),(1,0,0),[(.365,0),(.365,.024),(.3855,.024),(.3855,0)],material=M[PLASTIC],role="texture")
    k.el("switch-knob","unit",P([(.365,.225),(.3855,.225),(.3855,.273),(.365,.273)]),"black",role="texture",z=.024)
    k.fr("switch-knob","unit",E(0,.249,.024,.024),"black",role="texture",z=.3855)
    k.pl("switch-knob","unit",P([(.365,-.024),(.3855,-.024),(.3855,.024),(.365,.024)]),"black",role="texture",z=.273)
    pen(k,"cable-tail","unit","K",CABLE,"333,200,18,8 333,158,26,8")
    pen(k,"cable-motor","unit","K",CABLE,"333,294,-20,8 333,392,-20,8")
    hat=Hat("100",8)
    hat.draw(k)
    hat.crescent(k,25,62,254,72,5)
    hat.patch(k,"chalk","L",-112,340,((-46,22,-8),(-10,56,0),(26,46,10),(50,18,18)),5)
    hat.stroke(k,"grease-run-1",(-138,284),(-137,206),11,4)
    hat.stroke(k,"grease-run-2",(76,286),(77,206),11,4)
    slings(k,"K",WEB,((299,136),(330,344),(330,380),(319,418),(290,458),(236,502),(166,545),(129,559),(133,568),(170,554),(242,510),(298,464),(328,421),(339,381),(339,343),(307,136)),12.5,8,240,"texture")
    strap(k,[(144,300),(344,348),(380,348),(418,336),(458,304),(501,252),(538,206),(553,192),(561,172),(586,66),(594,0)],9,8)
def two_hundred(k):
    for n,x in enumerate((-350,0,350)):
        for i,z in enumerate((-245,0,245)):
            slab(k,f"foot-{n+1}-{i+1}","pallet","K",WOOD,(x-50,x+50),(0,90),(z-55,z+55),views=("e" if z<0 else "")+("f" if x>0 else ""))
    slab(k,"deck","pallet","W",WOOD,(-400,400),(90,144),(-300,300))
    curb(k,"K",30,(293,235),400,350,30,8,(120,60),None)
    plate(k,"base-tray","K",0,20,views="ef")
    plate(k,"base-plate","W",20,30,views="p")
    ring(k,"top-plate","unit","K",GALV,300,20,232,262.5)
    ring(k,"wheel","impeller","K",GALV,200,125,100,218,turned=True)
    guard(k,(),0,6,16,30,232,274)
    slab(k,"switch-box","unit","W",PLASTIC,(292,385),(174,300),(-45,45))
    hat=Hat("200",12)
    hat.draw(k)
    hat.crescent(k,25,60,260,92,8,2)
    slings(k,"K",WEB,((294,132),(328,344),(328,384),(290,449),(236,498),(126,558),(131,570),(244,508),(301,456),(340,387),(340,343),(306,132)),14,12,240,"texture")
    strap(k,[(144,300),(344,350),(384,350),(448,318),(502,262),(543,205),(558,188),(570,140),(592,0)],15,12)
def five_hundred(k):
    slab(k,"pallet-block","pallet","W",WOOD,(-400,400),(0,144),(-300,300))
    sign_curb(k)
    ring(k,"fan-drum","unit","K",GALV,297,0,0,230)
    ring(k,"wheel","impeller","K",GALV,200,0,105,218,turned=True)
    slab(k,"switch-box","unit","K",PLASTIC,(290,390),(144,299),(-50,50),role="texture")
    Hat("500",20).draw(k)
    strap(k,[(144,300),(359,342),(406,342),(491,252),(570,86),(590,0)],37.5,16)
def sign_curb(k):
    """🪧️ The curb of the sign: white flange and walls under one black rim round a real opening."""
    for id,ink,outer,y0,y1,plan in (("curb-flange","W",420,0,80,.012),("curb-wall","W",285,80,310,.02),("curb-rim","K",285,310,400,.03)):
        k.ext(id,"curb",SWATCH[ink],"top",clockwise(square(CURB,outer)),y0/1000,y1/1000,holes=[clockwise(square(CURB,200))],material=M[GALV],role="body")
        for add,c,z in ((k.el,CURB,outer/1000),(k.fr,0,(CURB+outer)/1000)):
            add(id,"curb",P(metres([(c-outer,y0),(c+outer,y0),(c+outer,y1),(c-outer,y1)])),SWATCH[ink],z=z)
        k.pl(id,"curb",P(metres([(CURB-outer,-outer),(CURB+outer,-outer),(CURB+outer,outer),(CURB-outer,outer)])),SWATCH[ink],z=plan)
    k.pl("curb-opening","curb",P(metres([(CURB-200,-200),(CURB+200,-200),(CURB+200,200),(CURB-200,200)])),"white",z=.04)
def figure(k,s):
    {"50":fifty,"100":hundred,"200":two_hundred,"500":five_hundred}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)

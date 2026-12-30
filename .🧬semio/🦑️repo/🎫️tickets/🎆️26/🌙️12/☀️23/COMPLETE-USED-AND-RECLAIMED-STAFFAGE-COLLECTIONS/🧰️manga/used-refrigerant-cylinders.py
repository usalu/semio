"""🧯️ Six squat toned recovery cylinders with white shoulders and black-rimmed open guards stand chained in an open steel frame; two black hoses hang over its rear rail, a scale and a white recovery machine wait ahead."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="used-refrigerant-cylinders"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["grey-enamel","yellow-enamel","brass","handwheel-plastic","galvanised-steel","fork-steel","hose-rubber","platform-aluminium","machine-housing","display-abs"]
GREY,YELLOW,BRASS,WHEEL,ZINC,FORK,HOSE,ALU,CASE,DISPLAY=range(10)
NOTES=text("Six squat toned recovery cylinders with white shoulders and black-rimmed open guards stand chained in an open steel frame; two black hoses hang over its rear rail, a scale and a white recovery machine wait ahead.","Sechs gedrungene getönte Rückgewinnungsflaschen mit weißen Schultern und schwarz gerandeten offenen Schutzkragen stehen angekettet in einem offenen Stahlrahmen; zwei schwarze Schläuche hängen über der hinteren Schiene, davor warten eine Waage und ein weißes Absauggerät.")
DECISIONS=bilingual_decisions([
["Tone-dark shells with one hard black shadow plane, white shoulders, white guard bands and cheeks with a toned turned-away cheek, black hoops and black foot rings; twin black valves with one white and one toned handwheel in the open hand holes; white frame on black runners, a beaded black chain; torn white label remnants, scuffs, stamp strokes, toned rust and one chipped cheek.","Dunkel getönte Mäntel mit einer harten schwarzen Schattenfläche, weiße Schultern, weiße Kragenbänder und Wangen mit getönter abgewandter Wange, schwarze Reifen und schwarze Fußringe; schwarze Zwillingsventile mit einem weißen und einem getönten Handrad in den offenen Grifföffnungen; weißer Rahmen auf schwarzen Kufen, eine geperlte schwarze Kette; weiße Reste abgerissener Etiketten, Schrammen, Prägestriche, getönter Rost und eine abgeplatzte Wange."],
["Tone-dark shells with a black shadow plane, white shoulders and white guard cheeks under a black hoop, one black valve block in the open hand holes; the frame turns black over a light-toned deck; one label remnant per view and one scuff.","Dunkel getönte Mäntel mit schwarzer Schattenfläche, weiße Schultern und weiße Kragenwangen unter schwarzem Reifen, ein schwarzer Ventilblock in den offenen Grifföffnungen; der Rahmen wird schwarz über einem hell getönten Boden; ein Etikettenrest je Ansicht und eine Schramme."],
["Toned shells with a black shadow plane, white shoulders with a white open collar round a dark well, a frame of black strokes round a white deck, a white scale and a white machine on a black base with a black grille.","Getönte Mäntel mit schwarzer Schattenfläche, weiße Schultern mit weißem offenem Kragen um einen dunklen Schacht, ein Rahmen aus schwarzen Strichen um einen weißen Boden, eine weiße Waage und ein weißes Gerät auf schwarzem Sockel mit schwarzem Gitter."],
["A sign: six white drums with one black shadow plane each and white caps in two rows on a white deck over black runners, black gates left and right, a black chain bar, black fork angles reaching under the deck, a white scale and a white box ahead.","Ein Zeichen: sechs weiße Trommeln mit je einer schwarzen Schattenfläche und weißen Kappen in zwei Reihen auf weißem Boden über schwarzen Kufen, schwarze Tore links und rechts, ein schwarzer Kettenbalken, schwarze Gabelwinkel, die unter den Boden greifen, davor eine weiße Waage und ein weißer Kasten."]],
["True cylinders of 298 and 228 mm in diameter, true pallet, forks, hoses, scale and machine; guard walls 6 mm at 1:50, 12 mm at 1:100 and 40 mm at 1:200 instead of 3 mm, the black hoop 22 mm high at 1:100; members and fork blades 75 mm and the rear drums 310 mm at 1:500.","Wahre Flaschen von 298 und 228 mm Durchmesser, wahre Palette, Gabeln, Schläuche, Waage und wahres Gerät; Kragenwände 6 mm bei 1:50, 12 mm bei 1:100 und 40 mm bei 1:200 statt 3 mm, der schwarze Reifen 22 mm hoch bei 1:100; Stäbe und Gabelblätter bei 1:500 75 mm und die hinteren Trommeln 310 mm."],
["The hollow of the closed shells, dip tubes, chain hooks, neck boss and girth weld; handwheels, ports, gauges, display cable, stamps and rust from 1:100; foot rings, valves, labels, black hoops and mid rails from 1:200; display, handle, machine ports, open guard and the tone of the shells at 1:500.","Hohlraum der geschlossenen Mäntel, Tauchrohre, Kettenhaken, Halsstutzen und Rundnaht; Handräder, Anschlüsse, Manometer, Anzeigekabel, Prägungen und Rost ab 1:100; Fußringe, Ventile, Etiketten, schwarze Reifen und mittlere Schienen ab 1:200; Anzeige, Griff, Geräteanschlüsse, offener Kragen und der Ton der Mäntel bei 1:500."])
VOLUME_DECISIONS=DECISIONS
BASE=140
REAR=(("cylinder-27-right",239,-310),("cylinder-27-mid",239,0),("cylinder-27-left",239,310))
FRONT=(("cylinder-12-service",509,-310),("cylinder-12-mid",509,0),("cylinder-12-left",509,310))
def ring(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def circle(cx,cz,r,n=28):
    return ring([((cz+r*math.sin(math.tau*i/n))/1000,(cx+r*math.cos(math.tau*i/n))/1000) for i in range(n)])
def profile(k,id,bone,ink,axis,material,sections,side=1,exp=3,role="body"):
    """👁️ As the library part, but the side elevation is painted as it is seen, from the right: the smallest z lies on top."""
    rows=[]
    for section in sections.split():
        x,y,z,r,t=map(float,section.split(","))
        rows.append((x/1000,y/1000+k.lift[1],side*z/1000,r/1000,t/1000))
    radii={"x":(None,3,4),"y":(3,None,4),"z":(3,4,None)}[axis]
    reach=lambda a,sign:max(sign*row[a]+(0 if radii[a] is None else row[radii[a]]) for row in rows)
    k.loft(id,bone,SWATCH[ink],axis,rows,e=exp,z=(reach(2,-1),reach(0,1),reach(1,1)),material=material,role=role)
def rod(k,id,bone,ink,slot,axis,a,b,r,role="body"):
    """🪈️ One round piece along an axis between two centres in millimetres."""
    profile(k,id,bone,ink,axis,M[slot],f"{a[0]},{a[1]},{a[2]},{r},{r} {b[0]},{b[1]},{b[2]},{r},{r}",exp=2,role=role)
def slab(k,id,bone,ink,slot,x,y,z,role="body",views="efp"):
    """🧱️ One sharp box from its three spans in millimetres, with its rectangle in the named views."""
    (x0,x1),(y0,y1),(z0,z1)=[(v[0]/1000,v[1]/1000) for v in (x,y,z)]
    k.box(id,bone,SWATCH[ink],((x0+x1)/2,(y0+y1)/2,(z0+z1)/2),(x1-x0,y1-y0,z1-z0),material=M[slot],role=role)
    if "e" in views:
        k.el(id,bone,P([(x0,y0),(x1,y0),(x1,y1),(x0,y1)]),SWATCH[ink],role=role,z=-z0)
    if "f" in views:
        k.fr(id,bone,P([(z0,y0),(z1,y0),(z1,y1),(z0,y1)]),SWATCH[ink],role=role,z=x1)
    if "p" in views:
        k.pl(id,bone,P([(x0,z0),(x1,z0),(x1,z1),(x0,z1)]),SWATCH[ink],role=role,z=y1)
def turned(k,id,bone,ink,slot,cx,cz,rows,over=(0,0),role="body",views="efp",solid=True):
    """🏺️ One turned part on the deck, rows `(height above the deck, radius)`; `over` lifts its depth in side and front view to the outer radius of its cylinder; without `solid` only the named views are drawn."""
    rows=[((y+BASE)/1000,r/1000) for y,r in rows]
    x,z,r=cx/1000,cz/1000,max(r for _,r in rows)
    if k.m and solid:
        k.m.rev(id,bone,SWATCH[ink],(x,0,z),(0,1,0),[(rows[0][0],0),*rows,(rows[-1][0],0)],material=M[slot],role=role)
    reach,plus=(over[0]/1000 or r),over[1]/1000
    depth=(reach-z+plus if "e" in views else None,x+reach+plus if "f" in views else None,max(y for y,_ in rows) if "p" in views else None)
    k.loft(id,bone,SWATCH[ink],"y",[(x,y,z,r,r) for y,r in rows],e=2,z=depth,role=role,material=M[slot],d3=False)
def hoop(k,id,bone,ink,slot,cx,cz,outer,inner,y0,y1,over,plan=True,role="body"):
    """⭕️ An open ring on the shoulder with a real hole; in plan it is one ring-shaped plane."""
    y0,y1=(y0+BASE)/1000,(y1+BASE)/1000
    x,z,r=cx/1000,cz/1000,outer/1000
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],"top",circle(cx,cz,outer),y0,y1,holes=[circle(cx,cz,inner)],material=M[slot],role=role)
    k.loft(id,bone,SWATCH[ink],"y",[(x,y,z,r,r) for y in (y0,y1)],e=2,z=((over[0]+over[1])/1000-z,x+(over[0]+over[1])/1000,None),material=M[slot],role=role,d3=False)
    if plan:
        edge=lambda q:[(x+q/1000*math.cos(math.tau*i/32),z+q/1000*math.sin(math.tau*i/32)) for i in range(33)]
        k.pl(id,bone,P(edge(outer)+edge(inner)[::-1]),SWATCH[ink],role=role,z=y1)
def sector(k,id,bone,ink,slot,cx,cz,r0,r1,a0,a1,y0,y1,over,side,front,role="body"):
    """🌗️ A curved plate about a cylinder between two radii and two angles from ahead towards the left; `side` and `front` are its depths over the cylinder, None leaves the view out."""
    arc=lambda r,a,b:[((cx+r*math.cos(math.radians(a+(b-a)*i/7)))/1000,(cz+r*math.sin(math.radians(a+(b-a)*i/7)))/1000) for i in range(8)]
    pts=arc(r1,a0,a1)+arc(r0,a1,a0)
    y0,y1=(y0+BASE)/1000,(y1+BASE)/1000
    xs,zs=[p[0] for p in pts],[p[1] for p in pts]
    if k.m:
        k.m.ext(id,bone,SWATCH[ink],"top",ring([(z,x) for x,z in pts]),y0,y1,material=M[slot],role=role)
    if side is not None:
        k.el(id,bone,P([(min(xs),y0),(max(xs),y0),(max(xs),y1),(min(xs),y1)]),SWATCH[ink],role=role,z=(over+side-cz)/1000)
    if front is not None:
        k.fr(id,bone,P([(min(zs),y0),(max(zs),y0),(max(zs),y1),(min(zs),y1)]),SWATCH[ink],role=role,z=(over+front+cx)/1000)
def patch(k,id,bone,ink,slot,cx,cz,r,deg,rows,over,view,thick=4,proud=2):
    """🏷️ A thin plate lying tangent on a cylinder at an angle, rows `(height above the deck, half width, shift along the tangent)`: label remnant, rust or chip."""
    c,s=math.cos(math.radians(deg)),math.sin(math.radians(deg))
    q=r+proud-thick
    turn=_quat([[-s,c,0],[0,0,1],[c,s,0]])
    sections=[{"at":[(cx+q*c-u*s)/1000,(y+BASE)/1000,(cz+q*s+u*c)/1000],"rx":w/1000,"ry":thick/1000,"exponent":12,"rotation":turn} for y,w,u in rows]
    if k.m:
        k.m.put(id,bone,SWATCH[ink],"loft",{"sections":sections,"capStart":True,"capEnd":True},role="texture",material=M[slot])
    if k.a:
        k._shape(((over+3-cz)/1000 if view=="e" else None,(over+3+cx)/1000 if view=="f" else None,None),id,bone,SWATCH[ink],"texture",None,[{**v,"at":k.local(bone,v["at"])} for v in sections])
def scuff(k,id,bone,ink,slot,cx,cz,r,a,b,w,over,view):
    """🖌️ One tapered stroke on a cylinder from `(angle, height)` to `(angle, height)`."""
    p,q=[((cx+r*math.cos(math.radians(d)))/1000,(y+BASE)/1000,(cz+r*math.sin(math.radians(d)))/1000) for d,y in (a,b)]
    k.cone(id,bone,SWATCH[ink],p,q,w/1000,0.0,z=((over+4-cz)/1000 if view=="e" else None,(over+4+cx)/1000 if view=="f" else None,None),material=M[slot])
def bar(k,id,bone,slot,x,y,z,views="efp"):
    """🖊️ A black member as a solid stroke at its true width, without a key line."""
    slab(k,id,bone,"K",slot,x,y,z,role="texture",views=views)
def fork(k,name,z,line,t,hook,role="body"):
    """🍴️ One fork arm as one angle: the blade of thickness `t` under the deck and the shank behind the closed rear; from ahead and from above the shank is its own shape, because the pallet stands between the two."""
    z0,z1=(z-50)/1000,(z+50)/1000
    pts=[(x/1000,y/1000) for x,y in line]
    if k.m:
        k.m.ext(f"fork-{name}","forks","black","side",ring(pts),z0,z1,material=M[FORK],role=role)
    k.el(f"fork-{name}","forks",P(pts),"black",role=role,z=-z0)
    x0,tip,top,t=min(x for x,_ in pts),max(x for x,_ in pts),max(y for _,y in pts),t/1000
    heel=max(x for x,y in pts if y==top)
    k.fr(f"fork-{name}","forks",P([(z0,0),(z1,0),(z1,t),(z0,t)]),"black",role=role,z=tip)
    k.fr(f"fork-{name}-shank","forks",P([(z0,0),(z1,0),(z1,top),(z0,top)]),"black",role=role,z=heel)
    k.pl(f"fork-{name}","forks",P([(heel,z0),(tip,z0),(tip,z1),(heel,z1)]),"black",role=role,z=t)
    k.pl(f"fork-{name}-shank","forks",P([(x0,z0),(heel,z0),(heel,z1),(x0,z1)]),"black",role=role,z=top)
    if hook:
        slab(k,f"fork-{name}-hook","forks","K",FORK,(-140,-120),(427,462),(z-50,z+50),role=role)
def frame(k,ink,levels,role="body"):
    for name,x,z in (("rear-right",(0,40),(-500,-460)),("rear-left",(0,40),(460,500)),("front-right",(640,680),(-500,-460)),("front-left",(640,680),(460,500))):
        slab(k,f"post-{name}","pallet",ink,ZINC,x,(140,840),z,role=role)
    for level,y in levels:
        slab(k,f"rail-rear-{level}","pallet",ink,ZINC,(0,40),y,(-460,460),role=role)
        slab(k,f"rail-right-{level}","pallet",ink,ZINC,(40,640),y,(-500,-460),role=role)
        slab(k,f"rail-left-{level}","pallet",ink,ZINC,(40,640),y,(460,500),role=role)
def fifty(k):
    slab(k,"runner-right","pallet","K",ZINC,(0,680),(0,100),(-440,-360))
    slab(k,"runner-left","pallet","K",ZINC,(0,680),(0,100),(360,440))
    slab(k,"deck-frame","pallet","W",ZINC,(0,680),(100,136),(-500,500))
    slab(k,"deck-plate","pallet","L",ZINC,(6,674),(136,140),(-494,494))
    frame(k,"W",(("mid",(440,480)),("top",(800,840))))
    links=" ".join(f"660,420,{-460+20*i},{(5,9)[i%2]},{(5,11)[i%2]}" for i in range(47))
    profile(k,"chain","pallet","K","z",M[ZINC],links,exp=2)
    slab(k,"runner-right-rust","pallet","L",ZINC,(70,190),(18,58),(-442,-440),role="texture",views="e")
    slab(k,"runner-left-rust","pallet","L",ZINC,(680,681),(12,52),(378,422),role="texture",views="f")
    for id,cx,cz in REAR:
        turned(k,id+"-foot-ring",id,"K",GREY,cx,cz,((0,125),(45,125)),views="ef")
        turned(k,id+"-shell",id,"D",GREY,cx,cz,((34,120),(50,134),(75,149),(425,149)),views="ef")
        sector(k,id+"-shade",id,"K",GREY,cx,cz,140,151,38,98,75,425,149,None,0.5,role="texture")
        turned(k,id+"-shoulder",id,"W",YELLOW,cx,cz,((425,149),(452,143),(476,122),(493,86),(498,60)),over=(149,0.6))
        turned(k,id+"-well",id,"L",YELLOW,cx,cz,((496,86),(502,86)),role="texture",views="p")
        hoop(k,id+"-guard-band",id,"W",YELLOW,cx,cz,95,89,476,515,(149,1.6),plan=False)
        sector(k,id+"-guard-cheek-left",id,"L",YELLOW,cx,cz,89,95,40,140,515,600,149,0.8,1.4)
        sector(k,id+"-guard-cheek-right",id,"W",YELLOW,cx,cz,89,95,220,320,515,600,149,1.8,1.4)
        hoop(k,id+"-guard-hoop",id,"K",YELLOW,cx,cz,95,78,597,613,(149,2.2))
        for name,z,ink in (("liquid",cz-30,"W"),("vapour",cz+30,"D")):
            slab(k,f"{id}-valve-{name}",id,"K",BRASS,(cx-13,cx+13),(BASE+500,BASE+568),(z-13,z+13))
            rod(k,f"{id}-port-{name}",id,"K",BRASS,"x",(cx+13,BASE+542,z),(cx+55,BASE+542,z),8)
            rod(k,f"{id}-wheel-{name}",id,ink,WHEEL,"y",(cx,BASE+568,z),(cx,BASE+587,z),22)
    for id,cx,cz in FRONT:
        turned(k,id+"-foot-ring",id,"K",GREY,cx,cz,((0,100),(40,100)),views="ef")
        turned(k,id+"-shell",id,"D",GREY,cx,cz,((30,96),(42,105),(60,114),(345,114)),views="ef")
        sector(k,id+"-shade",id,"K",GREY,cx,cz,106,116,38,98,60,345,114,None,0.5,role="texture")
        turned(k,id+"-shoulder",id,"W",YELLOW,cx,cz,((345,114),(366,109),(385,94),(399,70),(403,50)),over=(114,0.6))
        turned(k,id+"-well",id,"L",YELLOW,cx,cz,((401,76),(407,76)),role="texture",views="p")
        hoop(k,id+"-guard-band",id,"W",YELLOW,cx,cz,85,79,378,412,(114,1.6),plan=False)
        sector(k,id+"-guard-cheek-left",id,"L",YELLOW,cx,cz,79,85,40,140,412,503,114,0.8,1.4)
        sector(k,id+"-guard-cheek-right",id,"W",YELLOW,cx,cz,79,85,220,320,412,503,114,1.8,1.4)
        hoop(k,id+"-guard-hoop",id,"K",YELLOW,cx,cz,85,68,500,516,(114,2.2))
        for name,z,ink in (("liquid",cz-30,"W"),("vapour",cz+30,"D")):
            slab(k,f"{id}-valve-{name}",id,"K",BRASS,(cx-13,cx+13),(BASE+405,BASE+468),(z-13,z+13))
            rod(k,f"{id}-port-{name}",id,"K",BRASS,"x",(cx+13,BASE+445,z),(cx+55,BASE+445,z),8)
            rod(k,f"{id}-wheel-{name}",id,ink,WHEEL,"y",(cx,BASE+468,z),(cx,BASE+487,z),22)
    patch(k,"cylinder-27-right-label","cylinder-27-right","W",GREY,239,-310,149,-90,((170,30,20),(188,50,0),(226,50,0),(254,34,-16)),149,"e")
    patch(k,"cylinder-12-service-label","cylinder-12-service","W",GREY,509,-310,114,-90,((146,38,0),(184,38,0),(212,20,18)),114,"e")
    patch(k,"cylinder-12-service-label-front","cylinder-12-service","W",GREY,509,-310,114,-12,((190,16,-20),(212,38,0),(250,38,0)),114,"f")
    patch(k,"cylinder-12-mid-label","cylinder-12-mid","W",GREY,509,0,114,-8,((142,38,0),(190,38,0),(218,18,-20)),114,"f")
    patch(k,"cylinder-12-left-label","cylinder-12-left","W",GREY,509,310,114,-14,((176,18,18),(204,38,0),(246,38,0)),114,"f")
    patch(k,"cylinder-12-mid-foot-rust","cylinder-12-mid","L",GREY,509,0,100,-30,((1,26,0),(38,17,4)),114,"f")
    patch(k,"cylinder-12-service-foot-rust","cylinder-12-service","L",GREY,509,-310,100,-112,((1,24,0),(38,16,-4)),114,"e")
    patch(k,"cylinder-27-right-chip","cylinder-27-right","K",YELLOW,239,-310,95,-104,((550,4,8),(570,14,0),(594,18,-4)),149,"e")
    scuff(k,"cylinder-27-right-scuff-1","cylinder-27-right","K",GREY,239,-310,150,(-122,100),(-104,142),5,149,"e")
    scuff(k,"cylinder-27-right-scuff-2","cylinder-27-right","K",GREY,239,-310,150,(-112,92),(-96,130),4,149,"e")
    scuff(k,"cylinder-27-right-fold","cylinder-27-right","K",GREY,239,-310,150,(-36,86),(-36,290),9,149,"e")
    scuff(k,"cylinder-12-service-fold","cylinder-12-service","K",GREY,509,-310,115,(-36,70),(-36,290),8,114,"e")
    scuff(k,"cylinder-12-service-scuff-1","cylinder-12-service","K",GREY,509,-310,115,(-116,80),(-94,122),5,114,"e")
    scuff(k,"cylinder-12-mid-scuff-1","cylinder-12-mid","K",GREY,509,0,115,(-32,76),(-10,116),5,114,"f")
    scuff(k,"cylinder-12-mid-scuff-2","cylinder-12-mid","K",GREY,509,0,115,(-20,70),(0,104),4,114,"f")
    scuff(k,"cylinder-12-left-scuff-1","cylinder-12-left","K",GREY,509,310,115,(-36,110),(-8,160),5,114,"f")
    scuff(k,"cylinder-12-mid-chain-rub","cylinder-12-mid","W",GREY,509,0,115,(-40,262),(14,258),5,114,"f")
    scuff(k,"cylinder-12-left-chain-rub","cylinder-12-left","W",GREY,509,310,115,(-44,264),(4,259),5,114,"f")
    for n,d in enumerate((-22,-10,2)):
        scuff(k,f"cylinder-12-mid-stamp-{n+1}","cylinder-12-mid","K",YELLOW,509,0,110,(d,352),(d+3,372),4,114,"f")
        scuff(k,f"cylinder-12-service-stamp-{n+1}","cylinder-12-service","K",YELLOW,509,-310,110,(d-88,352),(d-85,372),4,114,"e")
    for name,z in (("liquid",-340),("vapour",-280)):
        rod(k,f"hose-{name}-fitting-valve","hose-1","K",BRASS,"y",(-15,442,z),(-15,476,z),10)
        rod(k,f"hose-{name}-1","hose-1","K",HOSE,"y",(-15,446,z),(-15,852,z),6)
        rod(k,f"hose-{name}-2","hose-2","K",HOSE,"x",(-21,846,z),(61,846,z),6)
        rod(k,f"hose-{name}-3","hose-3","K",HOSE,"y",(55,446,z),(55,852,z),6)
        rod(k,f"hose-{name}-fitting-machine","hose-3","K",BRASS,"y",(55,442,z),(55,476,z),10)
    for name,x,z in (("rear-right",850,-400),("rear-left",850,-220),("front-right",1030,-400),("front-left",1030,-220)):
        rod(k,f"platform-foot-{name}","scale","K",HOSE,"y",(x,0,z),(x,12,z),20)
    slab(k,"platform","scale","W",ALU,(820,1060),(12,45),(-430,-190))
    slab(k,"display-cable","scale","K",HOSE,(936,944),(16,24),(-190,-130))
    slab(k,"display","scale","K",DISPLAY,(860,1020),(0,29),(-130,-40))
    slab(k,"display-glass","scale","L",DISPLAY,(884,996),(29,30),(-108,-62),role="texture",views="p")
    for name,x,z in (("rear-right",1815,-390),("rear-left",1815,-230),("front-right",2155,-390),("front-left",2155,-230)):
        rod(k,f"machine-foot-{name}","machine","K",HOSE,"y",(x,0,z),(x,20,z),20)
    slab(k,"machine-base","machine","K",CASE,(1775,2195),(20,72),(-430,-190))
    slab(k,"machine-housing","machine","W",CASE,(1775,2195),(72,330),(-430,-190))
    slab(k,"machine-shade","machine","L",CASE,(1777,2193),(74,328),(-190,-188),role="texture",views="")
    for n,y in enumerate((110,146,182,218,254)):
        slab(k,f"machine-grille-{n+1}","machine","K",CASE,(2195,2197),(y,y+18),(-390,-230),role="texture",views="f")
    for n,x in enumerate((1990,2030,2070)):
        slab(k,f"machine-slot-{n+1}","machine","K",CASE,(x,x+16),(120,250),(-432,-430),role="texture",views="e")
    slab(k,"machine-handle-post-rear","machine","K",CASE,(1865,1885),(330,372),(-322,-298))
    slab(k,"machine-handle-post-front","machine","K",CASE,(2085,2105),(330,372),(-322,-298))
    slab(k,"machine-handle","machine","K",CASE,(1865,2105),(372,396),(-322,-298))
    for name,z,g in (("liquid",-340,-395),("vapour",-280,-225)):
        rod(k,f"machine-port-{name}","machine","K",BRASS,"x",(1755,270,z),(1775,270,z),8)
        rod(k,f"machine-gauge-{name}","machine","L",DISPLAY,"x",(1763,270,g),(1775,270,g),30)
    for name,z in (("right",-180),("left",180)):
        fork(k,name,z,((-120,0),(720,0),(720,14),(500,40),(-80,40),(-80,462),(-120,462)),40,True)
def hundred(k):
    bar(k,"runner-right","pallet",ZINC,(0,680),(0,100),(-440,-360))
    bar(k,"runner-left","pallet",ZINC,(0,680),(0,100),(360,440))
    bar(k,"deck","pallet",ZINC,(0,680),(100,136),(-500,500))
    slab(k,"deck-plate","pallet","L",ZINC,(20,660),(136,140),(-480,480))
    frame(k,"K",(("mid",(440,480)),("top",(800,840))),role="texture")
    rod(k,"chain","pallet","K",ZINC,"z",(660,420,-460),(660,420,460),8)
    for id,cx,cz in REAR:
        turned(k,id+"-foot-ring",id,"K",GREY,cx,cz,((0,125),(45,125)),role="texture",views="ef")
        turned(k,id+"-shell",id,"D",GREY,cx,cz,((40,124),(75,149),(425,149)),views="ef")
        sector(k,id+"-shade",id,"K",GREY,cx,cz,134,151,50,100,75,425,149,None,0.5,role="texture")
        turned(k,id+"-shoulder",id,"W",YELLOW,cx,cz,((425,149),(462,136),(492,90),(500,60)),over=(149,0.6))
        hoop(k,id+"-guard-band",id,"W",YELLOW,cx,cz,95,83,476,520,(149,1.6),plan=False)
        sector(k,id+"-guard-cheek-left",id,"W",YELLOW,cx,cz,83,95,40,140,520,592,149,0.8,1.4)
        sector(k,id+"-guard-cheek-right",id,"W",YELLOW,cx,cz,83,95,220,320,520,592,149,1.8,1.4)
        hoop(k,id+"-guard-hoop",id,"K",YELLOW,cx,cz,95,74,591,613,(149,2.2),role="texture")
        slab(k,id+"-valves",id,"K",BRASS,(cx-18,cx+18),(BASE+500,BASE+582),(cz-30,cz+30))
    for id,cx,cz in FRONT:
        turned(k,id+"-foot-ring",id,"K",GREY,cx,cz,((0,100),(40,100)),role="texture",views="ef")
        turned(k,id+"-shell",id,"D",GREY,cx,cz,((36,99),(60,114),(345,114)),views="ef")
        sector(k,id+"-shade",id,"K",GREY,cx,cz,100,116,50,100,60,345,114,None,0.5,role="texture")
        turned(k,id+"-shoulder",id,"W",YELLOW,cx,cz,((345,114),(374,105),(398,74),(404,50)),over=(114,0.6))
        hoop(k,id+"-guard-band",id,"W",YELLOW,cx,cz,85,73,378,418,(114,1.6),plan=False)
        sector(k,id+"-guard-cheek-left",id,"W",YELLOW,cx,cz,73,85,40,140,418,495,114,0.8,1.4)
        sector(k,id+"-guard-cheek-right",id,"W",YELLOW,cx,cz,73,85,220,320,418,495,114,1.8,1.4)
        hoop(k,id+"-guard-hoop",id,"K",YELLOW,cx,cz,85,64,494,516,(114,2.2),role="texture")
        slab(k,id+"-valves",id,"K",BRASS,(cx-18,cx+18),(BASE+404,BASE+485),(cz-28,cz+28))
    patch(k,"cylinder-27-right-label","cylinder-27-right","W",GREY,239,-310,149,-90,((152,54,0),(210,54,0),(248,28,-26)),149,"e",proud=4)
    patch(k,"cylinder-12-mid-label","cylinder-12-mid","W",GREY,509,0,114,-10,((130,44,0),(184,44,0),(218,22,-22)),114,"f",proud=4)
    scuff(k,"cylinder-12-service-scuff-1","cylinder-12-service","K",GREY,509,-310,115,(-122,84),(-80,170),10,114,"e")
    for name,z in (("liquid",-340),("vapour",-280)):
        rod(k,f"hose-{name}-1","hose-1","K",HOSE,"y",(-15,446,z),(-15,853,z),6)
        rod(k,f"hose-{name}-2","hose-2","K",HOSE,"x",(-22,846,z),(62,846,z),7.5)
        rod(k,f"hose-{name}-3","hose-3","K",HOSE,"y",(55,446,z),(55,853,z),6)
    slab(k,"platform","scale","W",ALU,(820,1060),(0,45),(-430,-190))
    slab(k,"display","scale","K",DISPLAY,(860,1020),(0,30),(-130,-40))
    slab(k,"machine-base","machine","K",CASE,(1775,2195),(0,72),(-430,-190))
    slab(k,"machine-housing","machine","W",CASE,(1775,2195),(72,330),(-430,-190))
    slab(k,"machine-shade","machine","L",CASE,(1779,2191),(76,326),(-190,-186),role="texture",views="")
    slab(k,"machine-grille-1","machine","K",CASE,(2195,2198),(118,154),(-392,-228),role="texture",views="f")
    slab(k,"machine-grille-2","machine","K",CASE,(2195,2198),(204,240),(-392,-228),role="texture",views="f")
    slab(k,"machine-handle-post-rear","machine","K",CASE,(1865,1885),(330,372),(-322,-298))
    slab(k,"machine-handle-post-front","machine","K",CASE,(2085,2105),(330,372),(-322,-298))
    slab(k,"machine-handle","machine","K",CASE,(1865,2105),(372,396),(-322,-298))
    slab(k,"machine-ports","machine","K",BRASS,(1755,1775),(255,285),(-355,-265))
    for name,z in (("right",-180),("left",180)):
        fork(k,name,z,((-120,0),(720,0),(720,18),(500,40),(-80,40),(-80,462),(-120,462)),40,True,role="texture")
def two_hundred(k):
    bar(k,"runner-right","pallet",ZINC,(0,680),(0,100),(-440,-360))
    bar(k,"runner-left","pallet",ZINC,(0,680),(0,100),(360,440))
    bar(k,"deck","pallet",ZINC,(0,680),(100,136),(-500,500))
    slab(k,"deck-plate","pallet","W",ZINC,(40,640),(136,140),(-460,460),role="texture",views="p")
    frame(k,"K",(("top",(800,840)),),role="texture")
    rod(k,"chain","pallet","K",ZINC,"z",(660,420,-460),(660,420,460),8)
    for id,cx,cz in REAR:
        turned(k,id+"-shell",id,"D",GREY,cx,cz,((0,125),(45,125),(75,149),(425,149)),views="ef")
        sector(k,id+"-shade",id,"K",GREY,cx,cz,120,151,52,100,75,425,149,None,0.5,role="texture")
        turned(k,id+"-shoulder",id,"W",YELLOW,cx,cz,((425,149),(470,132),(500,95)),over=(149,0.6))
        hoop(k,id+"-guard",id,"W",YELLOW,cx,cz,95,55,500,613,(149,1.6),plan=False)
        turned(k,id+"-well",id,"K",YELLOW,cx,cz,((500,55),(512,55)),role="texture",views="p")
    for id,cx,cz in FRONT:
        turned(k,id+"-shell",id,"D",GREY,cx,cz,((0,100),(40,100),(60,114),(345,114)),views="ef")
        sector(k,id+"-shade",id,"K",GREY,cx,cz,84,116,52,100,60,345,114,None,0.5,role="texture")
        turned(k,id+"-shoulder",id,"W",YELLOW,cx,cz,((345,114),(382,102),(404,85)),over=(114,0.6))
        hoop(k,id+"-guard",id,"W",YELLOW,cx,cz,85,48,404,516,(114,1.6),plan=False)
        turned(k,id+"-well",id,"K",YELLOW,cx,cz,((404,48),(416,48)),role="texture",views="p")
    for name,z in (("liquid",-340),("vapour",-280)):
        rod(k,f"hose-{name}-1","hose-1","K",HOSE,"y",(-15,446,z),(-15,852,z),6)
        rod(k,f"hose-{name}-3","hose-3","K",HOSE,"y",(55,446,z),(55,852,z),6)
    slab(k,"hose-saddle","hose-2","K",HOSE,(-30,70),(831,861),(-355,-265))
    slab(k,"platform","scale","W",ALU,(820,1060),(0,45),(-430,-190))
    slab(k,"display","scale","K",DISPLAY,(860,1020),(0,30),(-130,-40))
    slab(k,"machine-base","machine","K",CASE,(1775,2195),(0,72),(-430,-190))
    slab(k,"machine-housing","machine","W",CASE,(1775,2195),(72,330),(-430,-190))
    slab(k,"machine-grille","machine","K",CASE,(2195,2202),(120,250),(-390,-230),role="texture",views="f")
    slab(k,"machine-handle","machine","K",CASE,(1865,2105),(330,396),(-325,-295))
    slab(k,"machine-ports","machine","K",BRASS,(1745,1775),(255,285),(-355,-265))
    for name,z in (("right",-180),("left",180)):
        fork(k,name,z,((-120,0),(720,0),(720,40),(-80,40),(-80,462),(-120,462)),40,False,role="texture")
def gate(k,name,z0,z1):
    """🚪️ Both posts and the top rail of one side as one cut plate."""
    pts=[(0,.14),(0,.84),(.68,.84),(.68,.14),(.605,.14),(.605,.765),(.075,.765),(.075,.14)]
    if k.m:
        k.m.ext(f"gate-{name}","pallet","black","side",ring(pts),z0/1000,z1/1000,material=M[ZINC],role="texture")
    k.el(f"gate-{name}","pallet",P(pts),"black",role="texture",z=-z0/1000)
    k.fr(f"gate-{name}","pallet",P([(z0/1000,.14),(z1/1000,.14),(z1/1000,.84),(z0/1000,.84)]),"black",role="texture",z=.68)
    k.pl(f"gate-{name}","pallet",P([(0,z0/1000),(.68,z0/1000),(.68,z1/1000),(0,z1/1000)]),"black",role="texture",z=.84)
def shadow(k,id,cx,cz,r,top,w,front):
    """🌘️ The hard black shadow plane of one drum: a curved plate ahead and left, in the side view a strip of width `w` on the right, in the front view the same strip for the drums of the front row."""
    sector(k,id+"-shade",id,"K",GREY,cx,cz,r-w,r+3,40,100,0,top,r,None,None,role="texture")
    box=lambda u:P([((u+r-w)/1000,BASE/1000),((u+r)/1000,BASE/1000),((u+r)/1000,(BASE+top)/1000),((u+r-w)/1000,(BASE+top)/1000)])
    k.el(id+"-shade",id,box(cx),"black",role="texture",z=(r+0.5-cz)/1000)
    if front:
        k.fr(id+"-shade",id,box(cz),"black",role="texture",z=(r+0.5+cx)/1000)
def sign(k):
    bar(k,"runner-right","pallet",ZINC,(0,680),(0,100),(-440,-360))
    bar(k,"runner-left","pallet",ZINC,(0,680),(0,100),(360,440))
    bar(k,"deck","pallet",ZINC,(0,680),(100,136),(-500,500))
    slab(k,"deck-plate","pallet","W",ZINC,(75,605),(136,140),(-425,425),role="texture",views="p")
    gate(k,"right",-500,-425)
    gate(k,"left",425,500)
    bar(k,"rail-rear-top","pallet",ZINC,(0,75),(765,840),(-425,425))
    bar(k,"chain","pallet",ZINC,(605,680),(382,458),(-425,425))
    for id,cx,cz in REAR:
        turned(k,id+"-shell",id,"W",GREY,cx,cz,((0,155),(425,155)),role="texture",views="ef")
        shadow(k,id,cx,cz,155,425,50,False)
        turned(k,id+"-shoulder",id,"W",YELLOW,cx,cz,((425,149),(465,122),(486,95),(613,95)),over=(149,0.6),views="ep")
        turned(k,id+"-shoulder",id,"W",YELLOW,cx,cz,((425,149),(465,122),(486,95),(613,95)),over=(149,0.6),role="texture",views="f",solid=False)
    for id,cx,cz in FRONT:
        turned(k,id+"-shell",id,"W",GREY,cx,cz,((0,114),(345,114)),role="body" if id=="cylinder-12-service" else "texture",views="ef")
        shadow(k,id,cx,cz,114,345,40,True)
        turned(k,id+"-shoulder",id,"W",YELLOW,cx,cz,((345,114),(380,100),(400,90),(516,90)),over=(114,0.6))
    rod(k,"hose-strand-1","hose-1","K",HOSE,"y",(-15,446,-310),(-15,856,-310),10)
    rod(k,"hose-strand-3","hose-3","K",HOSE,"y",(55,446,-310),(55,856,-310),10)
    slab(k,"platform","scale","W",ALU,(820,1060),(0,75),(-430,-190))
    bar(k,"machine-base","machine",CASE,(1775,2195),(0,100),(-430,-190))
    slab(k,"machine-housing","machine","W",CASE,(1775,2195),(100,396),(-430,-190))
    for name,z in (("right",-180),("left",180)):
        fork(k,name,z,((-140,0),(600,0),(600,75),(-65,75),(-65,462),(-140,462)),75,False,role="texture")
def figure(k,s):
    {"50":fifty,"100":hundred,"200":two_hundred,"500":sign}[s](k)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)

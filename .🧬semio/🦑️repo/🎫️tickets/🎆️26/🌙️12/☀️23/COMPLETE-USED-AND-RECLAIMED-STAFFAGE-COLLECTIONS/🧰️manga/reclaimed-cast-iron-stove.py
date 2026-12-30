"""🔥️ A cast-iron column stove stands strapped on its pallet: three dark-toned drums between black belt rings, a black skirt on four black paws and a black cornice, the light sliding off them as one hard black plane and one white glint; two white webbing straps pull a steep tent over it, and the loose white flue elbow gapes at the black ash door."""
import sys,os,math
exec(open(os.path.join(os.path.dirname(os.path.abspath(sys.argv[0])), "ink-sections.py")).read())
SLUG="reclaimed-cast-iron-stove"
AUTHOR="semio manga atelier (Claude)"
CREATED="2026-12-24"
M=["cast-iron-rusted","cast-iron-blacked","cast-iron-sooted","furnace-cement","sheet-steel-blued","sheet-steel-plate","steel-bolt","steel-zinc","spruce-weathered","spruce-new","polyester-webbing"]
RUST,BLACKED,SOOT,CEMENT,BLUED,PLATE,BOLT,ZINC,TIMBER,FRESH,WEB=range(11)
NOTES=text("A cast-iron column stove stands strapped on its pallet: three dark-toned drums between black belt rings, a black skirt on four black paws and a black cornice, with one hard black shadow plane and one white glint; two straps pull a steep tent over it, and the loose white flue elbow gapes at the black ash door.","Ein gusseiserner Säulenofen steht verzurrt auf seiner Palette: drei dunkel getönte Trommeln zwischen schwarzen Gurtringen, ein schwarzer Sockelring auf vier schwarzen Tatzen und ein schwarzes Gesims, mit einer harten schwarzen Schattenfläche und einem weißen Glanzstrich; zwei Gurte spannen ein steiles Zelt darüber, und der lose weiße Rohrbogen klafft vor der schwarzen Aschentür.")
DECISIONS=bilingual_decisions([
["Dark-toned drums between black rings, black shadow planes and a white glint; rust as pale lozenges with black runs; black doors with white rubbed edges, the bright replacement bolt, the white rosette with black slots; white lid rim and knob, the hollow collar in its pale crust of cement; white elbow with a toned bend and an open black mouth; white straps with black ratchets and hooks; scorched pale hearth plate; white boards, one of them toned as the replacement, over black stringers and toned blocks.","Dunkel getönte Trommeln zwischen schwarzen Ringen, schwarze Schattenflächen und ein weißer Glanzstrich; Rost als helle Rauten mit schwarzen Läufern; schwarze Türen mit weiß geriebenen Kanten, der blanke Ersatzriegel, die weiße Rosette mit schwarzen Schlitzen; weißer Deckelrand und Knauf, der hohle Stutzen in seiner hellen Kittkruste; weißer Bogen mit getöntem Knick und offener schwarzer Mündung; weiße Gurte mit schwarzen Ratschen und Haken; angesengte helle Bodenplatte; weiße Bretter, eines als Ersatz getönt, über schwarzen Querbrettern und getönten Klötzen."],
["Dark-toned drums between black rings with one shadow plane and one glint, two rust lozenges; black doors with one white edge each and the bright bolt; hollow collar; white elbow of three pieces with an open mouth; white straps with black ratchets; pale plate; white boards over black stringers and skids.","Dunkel getönte Trommeln zwischen schwarzen Ringen mit einer Schattenfläche und einem Glanzstrich, zwei Rostrauten; schwarze Türen mit je einer weißen Kante und dem blanken Riegel; hohler Stutzen; weißer Bogen aus drei Stücken mit offener Mündung; weiße Gurte mit schwarzen Ratschen; helle Platte; weiße Bretter über schwarzen Querbrettern und Kufen."],
["The dark-toned column as the one tone between broad black rings, both doors and the lid turned to white planes, black straps, a white elbow in one outline with an open mouth, white boards on a black pallet.","Die dunkel getönte Säule als einziger Ton zwischen breiten schwarzen Ringen, beide Türen und der Deckel als weiße Flächen, schwarze Gurte, ein weißer Bogen in einem Umriss mit offener Mündung, weiße Bretter auf schwarzer Palette."],
["A sign: a toned column with a widened head, a black collar, a white door between two black strap strokes, a white elbow, a white plate on a black pallet.","Ein Zeichen: eine getönte Säule mit verbreitertem Kopf, ein schwarzer Stutzen, eine weiße Tür zwischen zwei schwarzen Gurtstrichen, ein weißer Bogen, eine weiße Platte auf schwarzer Palette."]],
["True column of 360 mm and 1.10 m under a 420 mm top plate, 1.306 m with pallet and collar; the straps run from the pallet ends to the edge of the top plate; belt rings 40 mm high at 1:200, collar 75 mm high and hearth plate 75 mm thick at 1:500.","Wahre Säule von 360 mm und 1,10 m unter einer Deckplatte von 420 mm, 1,306 m mit Palette und Stutzen; die Gurte laufen von den Palettenenden zur Kante der Deckplatte; Gurtringe bei 1:200 40 mm hoch, Stutzen bei 1:500 75 mm hoch und Bodenplatte 75 mm dick."],
["The hollow and the fireclay lining of the closed body, bolts and nails; rust runs, rosette, hinges, hooks and cement crust from 1:100; ratchets, latches and rust from 1:200; feet, belt rings, ash door and lid at 1:500.","Hohlraum und Schamottefutter des geschlossenen Körpers, Schrauben und Nägel; Rostläufer, Rosette, Scharniere, Haken und Kittkruste ab 1:100; Ratschen, Riegel und Rost ab 1:200; Füße, Gurtringe, Aschentür und Deckel bei 1:500."])
VOLUME_DECISIONS=DECISIONS
BASE=146
def ring(points):
    area=sum(p[0]*q[1]-q[0]*p[1] for p,q in zip(points,points[1:]+points[:1]))
    return points if area<0 else points[::-1]
def circle(cx,cz,r,n=28):
    return ring([((cz+r*math.sin(math.tau*i/n))/1000,(cx+r*math.cos(math.tau*i/n))/1000) for i in range(n)])
def slab(k,id,bone,ink,slot,x,y,z,role="body"):
    """🧱️ One sharp box from its three spans in millimetres above the ground, with its rectangle in every view."""
    (x0,x1),(y0,y1),(z0,z1)=[(v[0]/1000,v[1]/1000) for v in (x,y,z)]
    k.box(id,bone,SWATCH[ink],((x0+x1)/2,(y0+y1)/2,(z0+z1)/2),(x1-x0,y1-y0,z1-z0),material=M[slot],role=role)
    k.el(id,bone,P([(x0,y0),(x1,y0),(x1,y1),(x0,y1)]),SWATCH[ink],role=role,z=-z0)
    k.fr(id,bone,P([(z0,y0),(z1,y0),(z1,y1),(z0,y1)]),SWATCH[ink],role=role,z=x1)
    k.pl(id,bone,P([(x0,z0),(x1,z0),(x1,z1),(x0,z1)]),SWATCH[ink],role=role,z=y1)
def turned(k,id,ink,slot,rows,cx=0,cz=0,role="body",drawn=True):
    """🏺️ One casting of the stove turned about an upright axis, rows `(height above the stove base, radius)` in millimetres."""
    rows=[((y+BASE)/1000,r/1000) for y,r in rows]
    cx,cz=cx/1000,cz/1000
    if k.m:
        k.m.rev(id,"stove",SWATCH[ink],(cx,0,cz),(0,1,0),[(rows[0][0],0),*rows,(rows[-1][0],0)],material=M[slot],role=role)
    if drawn:
        r=max(r for _,r in rows)
        k.loft(id,"stove",SWATCH[ink],"y",[(cx,y,cz,r,r) for y,r in rows],e=2,z=(r-cz,cx+r,max(y for y,_ in rows)),role=role,material=M[slot],d3=False)
def tube(k,id,ink,slot,outer,inner,y0,y1,cx):
    """🕳️ The open flue collar: a ring with a real hole over a black floor."""
    y0,y1=(y0+BASE)/1000,(y1+BASE)/1000
    if k.m:
        k.m.ext(id,"stove",SWATCH[ink],"top",circle(cx,0,outer),y0,y1,holes=[circle(cx,0,inner)],material=M[slot])
        k.m.rev(id+"-bore","stove","black",(cx/1000,0,0),(0,1,0),[(y0,inner/1000),(y0+0.012,inner/1000)],material=M[slot],role="texture")
    k.loft(id,"stove",SWATCH[ink],"y",[(cx/1000,y,0,outer/1000,outer/1000) for y in (y0,y1)],e=2,z=(outer/1000,(cx+outer)/1000,y1),material=M[slot],d3=False)
    k.pl(id+"-bore","stove",E(cx/1000,0,inner/1000,inner/1000,0),"black",role="texture",z=y1+0.0005)
def sector(k,id,ink,slot,r0,r1,a0,a1,y0,y1,role="body",views="efp"):
    """🚪️ A curved plate on the drum between two radii and two angles from ahead towards the left."""
    n=6
    arc=lambda r,a,b:[(r/1000*math.cos(math.radians(a+(b-a)*i/n)),r/1000*math.sin(math.radians(a+(b-a)*i/n))) for i in range(n+1)]
    pts=arc(r1,a0,a1)+arc(r0,a1,a0)
    y0,y1=(y0+BASE)/1000,(y1+BASE)/1000
    xs,zs=[p[0] for p in pts],[p[1] for p in pts]
    if k.m:
        k.m.ext(id,"stove",SWATCH[ink],"top",ring([(z,x) for x,z in pts]),y0,y1,material=M[slot],role=role)
    if "e" in views:
        k.el(id,"stove",P([(min(xs),y0),(max(xs),y0),(max(xs),y1),(min(xs),y1)]),SWATCH[ink],role=role,z=-min(zs))
    if "f" in views:
        k.fr(id,"stove",P([(min(zs),y0),(max(zs),y0),(max(zs),y1),(min(zs),y1)]),SWATCH[ink],role=role,z=max(xs))
    if "p" in views:
        k.pl(id,"stove",P(pts),SWATCH[ink],role=role,z=y1)
def patch(k,id,ink,slot,r,deg,rows,view,proud=2,thick=4):
    """🔶️ A thin plate lying tangent on a drum at an angle, rows `(height, half width)`: rust lozenge, rust run or glint."""
    c,s=math.cos(math.radians(deg)),math.sin(math.radians(deg))
    q=(r+proud-thick)/1000
    turn=_quat([[-s,c,0],[0,0,1],[c,s,0]])
    sections=[{"at":[q*c,(y+BASE)/1000,q*s],"rx":w/1000,"ry":thick/1000,"exponent":12,"rotation":turn} for y,w in rows]
    if k.m:
        k.m.put(id,"stove",SWATCH[ink],"loft",{"sections":sections,"capStart":True,"capEnd":True},role="texture",material=M[slot])
    if k.a:
        over=r/1000+(0.0012 if ink in "KW" else 0.0008)
        k._shape((over if view=="e" else None,over if view=="f" else None,None),id,"stove",SWATCH[ink],"texture",None,[{**v,"at":k.local("stove",v["at"])} for v in sections])
def dark(k,id,r,y0,y1,shift,radius,edge):
    """🌘️ The shadow plane of a drum: a second drum pushed ahead and to the left, so that its hard edge stands proud from 35 to 95 degrees."""
    turned(k,id,"K",RUST,[(y0,radius),(y1,radius)],cx=shift[0],cz=shift[1],role="texture",drawn=False)
    a,b=(y0+BASE)/1000,(y1+BASE)/1000
    k.fr(id,"stove",P([(edge/1000,a),(r/1000,a),(r/1000,b),((edge+14)/1000,b)]),"black",role="texture",z=r/1000+0.0005)
def fold(k,id,r,y0,y1,shift,radius,x0,x1):
    """🌒️ The narrow black plane the side view sees: a slim drum pushed ahead and to the right."""
    turned(k,id,"K",RUST,[(y0,radius),(y1,radius)],cx=shift[0],cz=shift[1],role="texture",drawn=False)
    a,b=(y0+BASE)/1000,(y1+BASE)/1000
    for draw,m in ((k.el,1),(k.fr,-1)):
        draw(id,"stove",P([(m*x0/1000,a),(m*x1/1000,a),(m*x1/1000,b),(m*x0/1000,b)]),"black",role="texture",z=r/1000+0.0006)
def pin(k,id,bone,ink,slot,p,q,r0,r1,role="body"):
    """📍️ A round pin between two points in millimetres above the ground."""
    p,q=[tuple(v/1000 for v in w) for w in (p,q)]
    r0,r1=r0/1000,r1/1000
    k.cone(id,bone,SWATCH[ink],p,q,r0,r1,z=(max(r0-p[2],r1-q[2]),max(p[0]+r0,q[0]+r1),max(p[1]+r0,q[1]+r1)),role=role,material=M[slot])
def on(r,deg,y):
    return (r*math.cos(math.radians(deg)),y+BASE,r*math.sin(math.radians(deg)))
def band(k,id,bone,ink,slot,p,q,thick,z,wide,role="body"):
    """🎗️ One straight piece of strap or ratchet between two points `(x, y)` in millimetres, square to its run."""
    ends=[(p[0]/1000,p[1]/1000,z/1000),(q[0]/1000,q[1]/1000,z/1000)]
    k.limb(id,bone,SWATCH[ink],[(*k.local(bone,e),thick/1000,wide/1000) for e in ends],e=12,z=((wide-z)/1000,max(p[0],q[0])/1000+0.002,max(p[1],q[1])/1000-0.002),role=role,material=M[slot],turn=False)
def bend(k,id,ink,ends,drawn=True):
    """↪️ One mitred piece of the elbow: per end the centre `(x, y)`, the half axis in the bend plane and its angle."""
    sections=[]
    for x,y,rx,a in ends:
        c,s=math.cos(math.radians(a)),math.sin(math.radians(a))
        sections.append({"at":[x/1000,y/1000,0],"rx":rx/1000,"ry":0.062,"exponent":2,"rotation":_quat([[c,0,-s],[s,0,c],[0,-1,0]])})
    if k.m:
        k.m.put(id,"elbow",SWATCH[ink],"loft",{"sections":sections,"capStart":True,"capEnd":True},role="body",material=M[BLUED])
    if k.a and drawn:
        k._shape((0.062,max(x for x,*_ in ends)/1000+0.062,max(y for _,y,*_ in ends)/1000+0.062),id,"elbow",SWATCH[ink],"body",None,[{**v,"at":k.local("elbow",v["at"])} for v in sections])
def mouth(k,x0,x1,inner):
    """🕳️ The open end of the elbow: a pipe ring with a real hole and a black floor behind it."""
    n=24
    rim=lambda r:ring([((366+r*math.cos(math.tau*i/n))/1000,r*math.sin(math.tau*i/n)/1000) for i in range(n)])
    if k.m:
        k.m.ext("elbow-mouth","elbow","white","front",rim(62),x0/1000,x1/1000,holes=[rim(inner)],material=M[BLUED])
        k.m.rev("elbow-bore","elbow","black",(0,0.366,0),(1,0,0),[((x1-8)/1000,inner/1000),(x1/1000,inner/1000)],material=M[BLUED],role="texture")
    k.loft("elbow-mouth","elbow","white","x",[(x/1000,0.366,0,0.062,0.062) for x in (x0,x1)],e=2,z=(0.062,x1/1000,0.428),material=M[BLUED],d3=False)
def scorch(k,id,ink,pts,top):
    """🔥️ The burnt star on the hearth plate in front of the ash door, points `(x, z)`."""
    pts=[(x/1000,z/1000) for x,z in pts]
    if k.m:
        k.m.ext(id,"hearth-plate",SWATCH[ink],"top",ring([(z,x) for x,z in pts]),0.1455,top,material=M[PLATE],role="texture")
    k.pl(id,"hearth-plate",P(pts),SWATCH[ink],role="texture",z=top)
def straps(k,s):
    """⛺️ Two straps, each a chain of short end, long run and half band over the top, front and back; the body of the thick bar at 1:500 bends 6 mm below the drawn knee, so that the short end stands on the floor when it hangs from the hook."""
    ink="W" if s in ("50","100") else "K"
    t,wide,z={"50":(1.1,25,130),"100":(1.1,25,130),"200":(10,25,130),"500":(28,34,140)}[s]
    foot,knee,head={"50":((599,144),(546.9,275.7),(164,1245.6)),"100":((599,144),(546.9,275.7),(164,1245.6)),"200":((588.9,148),(538.4,276.1),(155.7,1242.3)),"500":((569.7,155),(521.9,276.1),(143,1235.7))}[s]
    role="body" if ink=="W" else "texture"
    if k.m and s=="500":
        knee=(524.3,270)
    for tag,side in (("l",1),("r",-1)):
        for end,way in (("front",1),("back",-1)):
            f,n,h=[(way*p[0],p[1]) for p in (foot,knee,head)]
            bone=f"strap-{tag}-{end}"
            band(k,bone+"-end",bone,ink,WEB,f,n,t,side*z,wide,role)
            band(k,bone+"-leg",bone+"-run",ink,WEB,n,h,t,side*z,wide,role)
            if s!="500":
                slab(k,bone+"-top",bone+"-top",ink,WEB,tuple(sorted((0,way*165))),(1246,1248),(side*z-wide,side*z+wide),role)
            if s=="50":
                slab(k,bone+"-hook","pallet","K",ZINC,tuple(sorted((way*600,way*608))),(96,146),(side*z-wide,side*z+wide))
        if s in ("50","100"):
            band(k,f"strap-{tag}-ratchet",f"strap-{tag}-ratchet","K",ZINC,(470.3,522),(426.3,633.6),16,side*z,30)
DECK=((255,400),(113.75,213.75),(-72.5,72.5),(-213.75,-113.75),(-400,-255))
def pallet(k,s):
    if s=="500":
        slab(k,"pallet-block","pallet","K",TIMBER,(-600,600),(0,144),(-400,400))
        return
    for n,z in enumerate(DECK):
        fresh=n==3 and s!="200"
        slab(k,f"deck-board-{n+1}","pallet","L" if fresh else "W",FRESH if n==3 else TIMBER,(-600,600),(122,144),z)
    if s=="200":
        slab(k,"deck-shadow","pallet","K",TIMBER,(-594,594),(100,122),(-394,394))
    for i,x in enumerate(((-600,-455),(-72.5,72.5),(455,600))):
        if s!="200":
            slab(k,f"stringer-{i+1}","pallet","K",TIMBER,x,(100,122),(-400,400))
        for j,z in enumerate(((300,400),(-72.5,72.5),(-400,-300))):
            slab(k,f"block-{i+1}-{j+1}","pallet","K" if s=="200" else "L",TIMBER,x,(0 if s=="200" else 22,100),z)
    if s!="200":
        for j,z in enumerate(((300,400),(-72.5,72.5),(-400,-300))):
            slab(k,f"bottom-board-{j+1}","pallet","W" if s=="50" else "K",TIMBER,(-600,600),(0,22),z)
    if s=="50":
        for i,(a,b) in enumerate((((-560,142,-330),(-180,142,-318)),((570,142,-300),(300,142,-312)),((560,142,340),(120,142,326)),((-575,142,300),(-300,142,310)),((-540,142,20),(-240,142,10)))):
            pin(k,f"deck-grain-{i+1}","pallet","K",TIMBER,a,b,3,0,role="texture")
FEET=(("front-l",115,115),("front-r",115,-115),("back-l",-115,115),("back-r",-115,-115))
def stove_50(k):
    for tag,x,z in FEET:
        turned(k,"foot-"+tag,"K",RUST,[(0,26),(12,28),(22,20),(55,18),(80,30)],x,z)
    turned(k,"base-skirt","K",RUST,[(80,205),(86,215),(105,215),(115,200)])
    turned(k,"ash-drum","D",RUST,[(115,190),(300,190)])
    turned(k,"belt-low","K",RUST,[(300,190),(304,200),(326,200),(330,190)])
    turned(k,"fire-drum","D",RUST,[(330,180),(800,180)])
    turned(k,"belt-high","K",RUST,[(800,180),(804,192),(826,192),(830,180)])
    turned(k,"upper-drum","D",RUST,[(830,180),(1035,180)])
    turned(k,"cornice","K",RUST,[(1035,182),(1050,186),(1070,197),(1088,206)])
    turned(k,"top-plate","K",RUST,[(1088,210),(1100,210)])
    turned(k,"top-face","D",RUST,[(1099,196),(1101,196)],role="texture")
    dark(k,"ash-dark",190,116,299,(12.7,27.2),164,109)
    dark(k,"fire-dark",180,331,799,(12.7,27.2),154,103)
    dark(k,"upper-dark",180,831,1034,(12.7,27.2),154,103)
    fold(k,"ash-fold",190,116,299,(70.7,-70.7),94,109,156)
    fold(k,"fire-fold",180,331,799,(70.7,-70.7),84,103,147)
    fold(k,"upper-fold",180,831,1034,(70.7,-70.7),84,103,147)
    patch(k,"glint-fire","W",RUST,180,-133,[(420,1),(560,9),(775,3)],"e")
    patch(k,"glint-upper","W",RUST,180,-133,[(850,3),(930,8),(1015,1)],"e")
    patch(k,"glint-front","W",RUST,180,-22,[(852,2),(950,8),(1022,1)],"f")
    patch(k,"rust-fire","L",RUST,180,-100,[(575,3),(640,40),(668,36),(745,4)],"e")
    patch(k,"rust-fire-run","K",RUST,180,-97,[(480,0.8),(600,5),(650,6)],"e",proud=4)
    patch(k,"rust-upper","L",RUST,180,-78,[(872,4),(925,34),(945,30),(1002,3)],"e")
    patch(k,"rust-upper-run","K",RUST,180,-80,[(840,0.8),(900,4),(930,5)],"e",proud=4)
    patch(k,"rust-ash","L",RUST,190,-104,[(140,4),(185,38),(215,42),(276,3)],"e")
    patch(k,"rust-front","L",RUST,180,4,[(850,3),(905,30),(935,34),(1000,4)],"f")
    patch(k,"rust-front-run","K",RUST,180,6,[(834,0.8),(880,4),(920,5)],"f",proud=4)
    sector(k,"fire-door","K",BLACKED,176,192,-33,33,420,680)
    sector(k,"fire-door-rub","W",BLACKED,191,193.5,-31,-27,440,664,role="texture",views="f")
    sector(k,"fire-door-sill","W",BLACKED,191,193.5,-27,18,424,436,role="texture",views="f")
    sector(k,"fire-door-panel","D",BLACKED,191,193.5,-18,24,470,640,role="texture",views="f")
    pin(k,"fire-door-bolt","stove","W",BOLT,on(190,-24,550),on(222,-24,550),9,13)
    pin(k,"fire-door-hinge-1","stove","K",BLACKED,on(189,36,455),on(189,36,495),7.5,7.5)
    pin(k,"fire-door-hinge-2","stove","K",BLACKED,on(189,36,605),on(189,36,645),7.5,7.5)
    sector(k,"ash-door","K",BLACKED,186,201.5,-27,27,150,280)
    sector(k,"ash-door-rub","W",BLACKED,200,203,-26,-22.5,158,272,role="texture",views="f")
    sector(k,"ash-door-head","W",BLACKED,200,203,-20,22,264,274,role="texture",views="f")
    pin(k,"ash-door-latch","stove","K",BLACKED,on(200,-18,217.5),on(228,-18,217.5),7,11)
    pin(k,"ash-door-hinge","stove","K",BLACKED,on(198,30,195),on(198,30,240),7.5,7.5)
    if k.m:
        k.m.rev("rosette","stove","white",(0,0.3635,0),(1,0,0),[(0.195,0.036),(0.2095,0.036)],material=M[BLACKED])
    k.loft("rosette","stove","white","x",[(x,0.3635,0,0.036,0.036) for x in (0.195,0.2095)],e=2,z=(0.036,0.2095,0.3995),material=M[BLACKED],d3=False)
    for i,(dy,dz) in enumerate(((1,1),(1,-1),(-1,-1),(-1,1))):
        pin(k,f"rosette-slot-{i+1}","stove","K",BLACKED,(208.5,363.5+dy*10,dz*10),(208.5,363.5+dy*20,dz*20),3,6,role="texture")
    pin(k,"rosette-boss","stove","K",BLACKED,(208,363.5,0),(220,363.5,0),8,7)
    turned(k,"lid","W",BLACKED,[(1100,80),(1108,80)],70)
    turned(k,"lid-face","K",BLACKED,[(1107,68),(1109.5,68)],70,role="texture")
    turned(k,"knob-neck","K",BLACKED,[(1108,11),(1126,9)],70)
    turned(k,"knob","W",BLACKED,[(1126,16),(1136,16),(1140,10)],70)
    turned(k,"cement-crust","L",CEMENT,[(1100,75),(1108,72),(1116,62)],-110)
    for i,(a,b) in enumerate((((-170,1254,-40),(-140,1262,-54)),((-52,1255,30),(-60,1263,8)),((-128,1255,72),(-112,1263,60)))):
        pin(k,f"cement-crack-{i+1}","stove","K",CEMENT,a,b,3.5,0.5,role="texture")
    tube(k,"flue-collar","D",SOOT,59,49,1100,1160,-110)
def stove_100(k):
    for tag,x,z in FEET:
        turned(k,"foot-"+tag,"K",RUST,[(0,28),(20,20),(80,30)],x,z)
    turned(k,"base-skirt","K",RUST,[(80,213),(115,213)])
    turned(k,"ash-drum","D",RUST,[(115,190),(300,190)])
    turned(k,"belt-low","K",RUST,[(300,200),(330,200)])
    turned(k,"fire-drum","D",RUST,[(330,180),(800,180)])
    turned(k,"belt-high","K",RUST,[(800,193),(830,193)])
    turned(k,"upper-drum","D",RUST,[(830,180),(1035,180)])
    turned(k,"cornice","K",RUST,[(1035,182),(1080,210),(1100,210)])
    turned(k,"top-face","D",RUST,[(1098,188),(1101,188)],role="texture")
    dark(k,"ash-dark",190,117,298,(25.4,54.4),138,109)
    dark(k,"fire-dark",180,332,798,(25.4,54.4),128,103)
    dark(k,"upper-dark",180,832,1033,(25.4,54.4),128,103)
    fold(k,"fire-fold",180,332,798,(70.7,-70.7),88,90,156)
    patch(k,"glint-fire","W",RUST,180,-130,[(400,2),(570,16),(785,4)],"e",proud=5,thick=7)
    patch(k,"rust-fire","L",RUST,180,-97,[(560,6),(645,42),(670,42),(752,6)],"e",proud=4,thick=6)
    patch(k,"rust-upper","L",RUST,180,2,[(845,6),(915,40),(945,40),(1015,6)],"f",proud=4,thick=6)
    sector(k,"fire-door","K",BLACKED,174,196,-33,33,420,680)
    sector(k,"fire-door-rub","W",BLACKED,194,200,-30,-24,440,660,role="texture",views="f")
    sector(k,"fire-door-panel","D",BLACKED,194,200,-14,22,465,640,role="texture",views="f")
    pin(k,"fire-door-bolt","stove","W",BOLT,on(194,-23,550),on(226,-23,550),13,17)
    sector(k,"ash-door","K",BLACKED,184,206,-27,27,150,280)
    sector(k,"ash-door-rub","W",BLACKED,204,210,-25,-19,162,268,role="texture",views="f")
    turned(k,"lid","K",BLACKED,[(1100,80),(1112,80)],70)
    turned(k,"knob","W",BLACKED,[(1112,17),(1138,17)],70)
    tube(k,"flue-collar","D",SOOT,59,44,1100,1160,-110)
def stove_200(k):
    for tag,x,z in FEET:
        turned(k,"foot-"+tag,"K",RUST,[(6,30),(80,30)],x,z)
    turned(k,"base-skirt","K",RUST,[(80,215),(120,215)])
    turned(k,"ash-drum","D",RUST,[(120,190),(293,190)])
    turned(k,"belt-low","K",RUST,[(293,200),(335,200)])
    turned(k,"fire-drum","D",RUST,[(335,180),(795,180)])
    turned(k,"belt-high","K",RUST,[(795,195),(836,195)])
    turned(k,"upper-drum","D",RUST,[(836,180),(1030,180)])
    turned(k,"cornice","K",RUST,[(1030,182),(1070,210),(1100,210)])
    turned(k,"top-face","D",RUST,[(1095,172),(1101,172)],role="texture")
    dark(k,"fire-dark",180,338,792,(47.3,101.5),83,103)
    patch(k,"glint-fire","W",RUST,180,-125,[(420,4),(570,24),(770,6)],"e",proud=8,thick=12)
    sector(k,"fire-door","W",BLACKED,160,192,-29,29,420,680)
    sector(k,"ash-door","W",BLACKED,170,202,-27,27,150,270)
    turned(k,"lid","W",BLACKED,[(1100,80),(1122,80)],70)
    tube(k,"flue-collar","K",SOOT,59,38,1100,1160,-110)
def stove_500(k):
    turned(k,"stove-body","D",RUST,[(73,180),(1020,180)])
    turned(k,"stove-head","D",RUST,[(1020,210),(1100,210)])
    turned(k,"flue-collar","K",SOOT,[(1100,60),(1175,60)],-110)
    sector(k,"fire-door","W",BLACKED,125,195,-30,30,420,680)
def elbow(k,s):
    if s=="50":
        bend(k,"elbow-socket","W",[(460,146,62,0),(460,278,64.2,15)])
        bend(k,"elbow-bend-low","L",[(460,278,64.2,15),(428,334,64.2,45)])
        bend(k,"elbow-bend-high","L",[(428,334,64.2,45),(372,366,64.2,75)])
        bend(k,"elbow-arm","W",[(372,366,64.2,75),(300,366,62,90)])
        mouth(k,240,300,50)
    elif s=="100":
        bend(k,"elbow-socket","W",[(460,146,62,0),(460,296,67.1,22.5)])
        bend(k,"elbow-bend","L",[(460,296,67.1,22.5),(390,366,67.1,67.5)])
        bend(k,"elbow-arm","W",[(390,366,67.1,67.5),(300,366,62,90)])
        mouth(k,240,300,46)
    elif s=="200":
        bend(k,"elbow-socket","W",[(460,152,62,0),(460,296,67.1,22.5)],False)
        bend(k,"elbow-bend","W",[(460,296,67.1,22.5),(390,366,67.1,67.5)],False)
        bend(k,"elbow-arm","W",[(390,366,67.1,67.5),(300,366,62,90)],False)
        k.el("elbow-bend","elbow",P([(.522,.152),(.522,.322),(.416,.428),(.3,.428),(.3,.304),(.364,.304),(.398,.27),(.398,.152)]),"white",z=.062)
        k.fr("elbow-bend","elbow",P([(-.062,.152),(.062,.152),(.062,.366),(.044,.41),(0,.428),(-.044,.41),(-.062,.366)]),"white",z=.522)
        k.pl("elbow-bend","elbow",P([(.3,-.062),(.46,-.062),(.504,-.044),(.522,0),(.504,.044),(.46,.062),(.3,.062)]),"white",z=.428)
        mouth(k,240,300,42)
    else:
        side=[(.522,.219),(.522,.322),(.416,.428),(.24,.428),(.24,.304),(.398,.304),(.398,.219)]
        if k.m:
            k.m.ext("elbow-bend","elbow","white","side",ring(side),-.062,.062,material=M[BLUED])
        k.el("elbow-bend","elbow",P(side),"white",z=.062)
        k.fr("elbow-bend","elbow",P([(-.062,.219),(.062,.219),(.062,.428),(-.062,.428)]),"white",z=.522)
        k.pl("elbow-bend","elbow",P([(.24,-.062),(.522,-.062),(.522,.062),(.24,.062)]),"white",z=.428)
def figure(k,s):
    pallet(k,s)
    slab(k,"hearth-plate","hearth-plate","L" if s in ("50","100") else "W",PLATE,(-450,550),(144,{"50":146,"100":146,"200":152,"500":219}[s]),(-400,400))
    if s=="50":
        scorch(k,"scorch","D",((60,-96),(132,-104),(200,-150),(192,-92),(282,-96),(236,-40),(318,6),(232,34),(274,104),(188,88),(170,146),(116,100),(52,118),(68,60),(14,24),(62,-20),(22,-70)),0.1475)
        scorch(k,"scorch-core","K",((84,-58),(120,-84),(138,-52),(208,-58),(174,-10),(230,24),(156,38),(142,82),(106,54),(70,66),(86,20),(60,-14)),0.1485)
    if s=="100":
        scorch(k,"scorch","K",((66,-80),(140,-120),(156,-76),(270,-84),(212,-10),(286,72),(162,70),(132,124),(96,64),(20,70),(60,-6),(16,-60)),0.149)
    {"50":stove_50,"100":stove_100,"200":stove_200,"500":stove_500}[s](k)
    elbow(k,s)
    straps(k,s)
def draw(a,s):
    figure(Kit(SLUG,a,None),s)
def model(m,s):
    figure(Kit(SLUG,None,m),s)
